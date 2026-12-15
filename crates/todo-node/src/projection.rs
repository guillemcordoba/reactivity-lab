//! The SQLite read model built from the topics' operations.
//!
//! Every row is last-writer-wins on an [`OpVersion`], and deleted todos stay
//! as tombstones so a late `SetTodo` cannot bring them back.

use std::path::Path;

use sqlx::FromRow;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};

use crate::events::{ProfileEvent, TodoListEvent};
use crate::model::{Profile, Todo, TodoId};
use crate::ops::{ProfileOp, TodoListOp};

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS profiles (
    owner TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    version TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS todos (
    id TEXT PRIMARY KEY,
    text TEXT NOT NULL,
    created_version TEXT NOT NULL,
    version TEXT NOT NULL,
    deleted INTEGER NOT NULL DEFAULT 0
);
"#;

/// Orders concurrent writes: timestamp first, operation hash to break ties.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OpVersion(String);

impl OpVersion {
    pub fn new(timestamp: u64, op: p2panda::Hash) -> Self {
        Self(format!("{timestamp:020}-{op}"))
    }
}

#[derive(Clone)]
pub struct Projection {
    pool: SqlitePool,
}

#[derive(FromRow)]
struct TodoRow {
    id: String,
    text: String,
}

impl Projection {
    pub async fn open(path: &Path) -> anyhow::Result<Self> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true);
        let pool = SqlitePool::connect_with(options).await?;
        sqlx::raw_sql(SCHEMA).execute(&pool).await?;
        Ok(Self { pool })
    }

    pub async fn profile(&self, owner: p2panda::VerifyingKey) -> anyhow::Result<Option<Profile>> {
        let name: Option<(String,)> = sqlx::query_as("SELECT name FROM profiles WHERE owner = ?")
            .bind(owner.to_string())
            .fetch_optional(&self.pool)
            .await?;
        Ok(name.map(|(name,)| Profile { name }))
    }

    pub async fn todos(&self) -> anyhow::Result<Vec<Todo>> {
        let rows: Vec<TodoRow> =
            sqlx::query_as("SELECT id, text FROM todos WHERE deleted = 0 ORDER BY created_version")
                .fetch_all(&self.pool)
                .await?;
        Ok(rows
            .into_iter()
            .map(|row| Todo {
                id: row.id.into(),
                text: row.text,
            })
            .collect())
    }

    pub async fn apply_profile_op(
        &self,
        owner: p2panda::VerifyingKey,
        op: &ProfileOp,
        version: OpVersion,
    ) -> anyhow::Result<Option<ProfileEvent>> {
        let ProfileOp::SetProfile(profile) = op;
        let applied = sqlx::query(
            "INSERT INTO profiles (owner, name, version) VALUES (?1, ?2, ?3)
             ON CONFLICT (owner) DO UPDATE SET name = ?2, version = ?3
             WHERE ?3 > profiles.version",
        )
        .bind(owner.to_string())
        .bind(&profile.name)
        .bind(&version.0)
        .execute(&self.pool)
        .await?
        .rows_affected()
            > 0;
        Ok(applied.then(|| ProfileEvent::ProfileSet {
            profile: profile.clone(),
        }))
    }

    pub async fn apply_todo_list_op(
        &self,
        op: &TodoListOp,
        version: OpVersion,
    ) -> anyhow::Result<Option<TodoListEvent>> {
        match op {
            TodoListOp::SetTodo { todo, text } => self.set_todo(todo, text, version).await,
            TodoListOp::DeleteTodo { todo } => self.delete_todo(todo, version).await,
        }
    }

    async fn set_todo(
        &self,
        todo_id: &TodoId,
        text: &str,
        version: OpVersion,
    ) -> anyhow::Result<Option<TodoListEvent>> {
        let applied = sqlx::query(
            "INSERT INTO todos (id, text, created_version, version) VALUES (?1, ?2, ?3, ?3)
             ON CONFLICT (id) DO UPDATE SET text = ?2, version = ?3
             WHERE todos.deleted = 0 AND ?3 > todos.version",
        )
        .bind(todo_id.as_str())
        .bind(text)
        .bind(&version.0)
        .execute(&self.pool)
        .await?
        .rows_affected()
            > 0;
        Ok(applied.then(|| TodoListEvent::TodoUpserted {
            todo: Todo {
                id: todo_id.clone(),
                text: text.to_string(),
            },
        }))
    }

    async fn delete_todo(
        &self,
        todo_id: &TodoId,
        version: OpVersion,
    ) -> anyhow::Result<Option<TodoListEvent>> {
        let applied = sqlx::query(
            "INSERT INTO todos (id, text, created_version, version, deleted) VALUES (?1, '', ?2, ?2, 1)
             ON CONFLICT (id) DO UPDATE SET text = '', deleted = 1
             WHERE todos.deleted = 0",
        )
        .bind(todo_id.as_str())
        .bind(&version.0)
        .execute(&self.pool)
        .await?
        .rows_affected()
            > 0;
        Ok(applied.then(|| TodoListEvent::TodoRemoved {
            todo_id: todo_id.clone(),
        }))
    }
}
