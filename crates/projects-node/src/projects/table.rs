use sqlx::SqlitePool;

use super::{ProjectId, ProjectSummary, Task, TaskId};

/// `joined` is local to this node and never synced. Deleted tasks stay as
/// tombstones, so a late `UpdateTask` cannot bring them back.
#[derive(Clone)]
pub(super) struct ProjectsTable {
    pool: SqlitePool,
}

impl ProjectsTable {
    pub(super) async fn create(pool: &SqlitePool) -> anyhow::Result<Self> {
        sqlx::raw_sql(
            "CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY,
                joined INTEGER NOT NULL DEFAULT 0,
                name TEXT NOT NULL DEFAULT '',
                name_version TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS tasks (
                project_id TEXT NOT NULL,
                id TEXT NOT NULL,
                text TEXT NOT NULL,
                created_version TEXT NOT NULL,
                version TEXT NOT NULL,
                deleted INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (project_id, id)
            )",
        )
        .execute(pool)
        .await?;
        Ok(Self { pool: pool.clone() })
    }

    pub(super) async fn joined(&self) -> anyhow::Result<Vec<ProjectSummary>> {
        let projects =
            sqlx::query_as("SELECT id, name FROM projects WHERE joined = 1 ORDER BY rowid")
                .fetch_all(&self.pool)
                .await?;
        Ok(projects)
    }

    pub(super) async fn summary(&self, project_id: &ProjectId) -> anyhow::Result<ProjectSummary> {
        let project = sqlx::query_as("SELECT id, name FROM projects WHERE id = ?")
            .bind(&project_id.0)
            .fetch_one(&self.pool)
            .await?;
        Ok(project)
    }

    /// Returns whether this node was not in the project already.
    pub(super) async fn join(&self, project_id: &ProjectId) -> anyhow::Result<bool> {
        let written = sqlx::query(
            "INSERT INTO projects (id, joined) VALUES (?1, 1)
             ON CONFLICT (id) DO UPDATE SET joined = 1 WHERE projects.joined = 0",
        )
        .bind(&project_id.0)
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(written > 0)
    }

    pub(super) async fn is_joined(&self, project_id: &ProjectId) -> anyhow::Result<bool> {
        let joined: Option<(i64,)> =
            sqlx::query_as("SELECT 1 FROM projects WHERE id = ? AND joined = 1")
                .bind(&project_id.0)
                .fetch_optional(&self.pool)
                .await?;
        Ok(joined.is_some())
    }

    /// Returns whether this node was in the project.
    pub(super) async fn leave(&self, project_id: &ProjectId) -> anyhow::Result<bool> {
        let written = sqlx::query("UPDATE projects SET joined = 0 WHERE id = ? AND joined = 1")
            .bind(&project_id.0)
            .execute(&self.pool)
            .await?
            .rows_affected();
        Ok(written > 0)
    }

    /// Last writer wins. Returns whether this write was the last.
    pub(super) async fn rename(
        &self,
        project_id: &ProjectId,
        name: &str,
        written: &str,
    ) -> anyhow::Result<bool> {
        let written = sqlx::query(
            "INSERT INTO projects (id, name, name_version) VALUES (?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET name = ?2, name_version = ?3
             WHERE ?3 > projects.name_version",
        )
        .bind(&project_id.0)
        .bind(name)
        .bind(written)
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(written > 0)
    }

    pub(super) async fn tasks(&self, project_id: &ProjectId) -> anyhow::Result<Vec<Task>> {
        let tasks = sqlx::query_as(
            "SELECT id, project_id, text FROM tasks
             WHERE project_id = ? AND deleted = 0 ORDER BY created_version",
        )
        .bind(&project_id.0)
        .fetch_all(&self.pool)
        .await?;
        Ok(tasks)
    }

    /// `None` if the task is not there or was deleted.
    pub(super) async fn task(
        &self,
        project_id: &ProjectId,
        task: &TaskId,
    ) -> anyhow::Result<Option<Task>> {
        let task = sqlx::query_as(
            "SELECT id, project_id, text FROM tasks
             WHERE project_id = ? AND id = ? AND deleted = 0",
        )
        .bind(&project_id.0)
        .bind(&task.0)
        .fetch_optional(&self.pool)
        .await?;
        Ok(task)
    }

    /// Returns whether this changed anything. If an update got here first,
    /// the task keeps the update's text and takes its place in the list from
    /// when it was created.
    pub(super) async fn create_task(
        &self,
        project_id: &ProjectId,
        task: &TaskId,
        text: &str,
        written: &str,
    ) -> anyhow::Result<bool> {
        let changed = sqlx::query(
            "INSERT INTO tasks (project_id, id, text, created_version, version) VALUES (?1, ?2, ?3, ?4, ?4)
             ON CONFLICT (project_id, id) DO UPDATE SET created_version = ?4
             WHERE tasks.deleted = 0 AND ?4 < tasks.created_version",
        )
        .bind(&project_id.0)
        .bind(&task.0)
        .bind(text)
        .bind(written)
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(changed > 0)
    }

    /// Last writer wins. Returns whether this write was the last. An update
    /// that gets here before its task's create is kept, not dropped.
    pub(super) async fn update_task(
        &self,
        project_id: &ProjectId,
        task: &TaskId,
        text: &str,
        written: &str,
    ) -> anyhow::Result<bool> {
        let changed = sqlx::query(
            "INSERT INTO tasks (project_id, id, text, created_version, version) VALUES (?1, ?2, ?3, ?4, ?4)
             ON CONFLICT (project_id, id) DO UPDATE SET text = ?3, version = ?4
             WHERE tasks.deleted = 0 AND ?4 > tasks.version",
        )
        .bind(&project_id.0)
        .bind(&task.0)
        .bind(text)
        .bind(written)
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(changed > 0)
    }

    /// A delete always wins. Returns whether the task was there to delete.
    pub(super) async fn delete_task(
        &self,
        project_id: &ProjectId,
        task: &TaskId,
        written: &str,
    ) -> anyhow::Result<bool> {
        let changed = sqlx::query(
            "INSERT INTO tasks (project_id, id, text, created_version, version, deleted) VALUES (?1, ?2, '', ?3, ?3, 1)
             ON CONFLICT (project_id, id) DO UPDATE SET text = '', deleted = 1
             WHERE tasks.deleted = 0",
        )
        .bind(&project_id.0)
        .bind(&task.0)
        .bind(written)
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(changed > 0)
    }
}
