//! Projects and their tasks. Each project is a topic of its own, derived from
//! the project's id: a node opens it when it creates or joins the project,
//! reopens it at every start, and closes it when it leaves.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use futures::Stream;
use rand::Rng;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use tokio::sync::Mutex;

use crate::events::{Events, MissedEvents};
use crate::topic::Topic;
use crate::topics::{OpVersion, OpenTopic, Reducer, Topics};

fn random_id() -> String {
    let bytes: [u8; 16] = rand::rng().random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProjectId(String);

impl From<String> for ProjectId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl fmt::Display for ProjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskId(String);

impl From<String> for TaskId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummary {
    #[sqlx(try_from = "String")]
    pub id: ProjectId,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    #[sqlx(try_from = "String")]
    pub id: TaskId,
    #[sqlx(try_from = "String")]
    pub project_id: ProjectId,
    pub text: String,
}

/// Which projects this node is in, and what they are called.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ProjectsEvent {
    ProjectUpserted { project: ProjectSummary },
    ProjectRemoved { project_id: ProjectId },
}

/// What happens inside one project.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ProjectEvent {
    TaskUpserted { task: Task },
    TaskRemoved { task_id: TaskId },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ProjectOp {
    Rename { name: String },
    SetTask { task: TaskId, text: String },
    DeleteTask { task: TaskId },
}

fn project_topic(project_id: &ProjectId) -> Topic<ProjectOp> {
    Topic::derive(&[b"project:", project_id.0.as_bytes()])
}

/// The projects this node is in.
#[derive(Clone)]
pub struct Projects {
    topics: Topics,
    table: ProjectsTable,
    events: Events<ProjectsEvent>,
    open: Arc<Mutex<HashMap<ProjectId, OpenProject>>>,
}

#[derive(Clone)]
struct OpenProject {
    topic: OpenTopic<ProjectOp>,
    events: Events<ProjectEvent>,
}

impl Projects {
    pub(crate) async fn open(topics: &Topics, pool: &SqlitePool) -> anyhow::Result<Self> {
        let projects = Self {
            topics: topics.clone(),
            table: ProjectsTable::create(pool).await?,
            events: Events::new(),
            open: Arc::default(),
        };
        for project in projects.table.joined().await? {
            projects.open_project(&project.id).await?;
        }
        Ok(projects)
    }

    pub async fn all(&self) -> anyhow::Result<Vec<ProjectSummary>> {
        self.table.joined().await
    }

    pub async fn create_project(&self, name: String) -> anyhow::Result<Project> {
        let project = self.join_project(ProjectId(random_id())).await?;
        project.rename(name).await?;
        Ok(project)
    }

    /// Starts syncing a project someone else created. Its name and tasks
    /// arrive once a peer that has them is found.
    pub async fn join_project(&self, project_id: ProjectId) -> anyhow::Result<Project> {
        let open = self.open_project(&project_id).await?;
        if self.table.join(&project_id).await? {
            let project = self.table.summary(&project_id).await?;
            self.events
                .announce(ProjectsEvent::ProjectUpserted { project });
        }
        Ok(self.handle(project_id, open))
    }

    /// Stops syncing the project. It stays with every other node that is in it.
    pub async fn leave_project(&self, project_id: ProjectId) -> anyhow::Result<()> {
        if let Some(open) = self.open.lock().await.remove(&project_id) {
            open.topic.close().await?;
        }
        if self.table.leave(&project_id).await? {
            self.events
                .announce(ProjectsEvent::ProjectRemoved { project_id });
        }
        Ok(())
    }

    /// Fails if this node is not in the project.
    pub async fn project(&self, project_id: ProjectId) -> anyhow::Result<Project> {
        let open = self.open.lock().await.get(&project_id).cloned();
        let open = open.ok_or_else(|| anyhow::anyhow!("not in project {project_id}"))?;
        Ok(self.handle(project_id, open))
    }

    pub fn events(
        &self,
    ) -> impl Stream<Item = Result<ProjectsEvent, MissedEvents>> + Send + 'static + use<> {
        self.events.subscribe()
    }

    async fn open_project(&self, project_id: &ProjectId) -> anyhow::Result<OpenProject> {
        let mut open = self.open.lock().await;
        if let Some(open_project) = open.get(project_id) {
            return Ok(open_project.clone());
        }
        let events = Events::new();
        let reducer = ProjectReducer {
            project_id: project_id.clone(),
            table: self.table.clone(),
            projects_events: self.events.clone(),
            events: events.clone(),
        };
        let topic = self.topics.open(project_topic(project_id), reducer).await?;
        let open_project = OpenProject { topic, events };
        open.insert(project_id.clone(), open_project.clone());
        Ok(open_project)
    }

    fn handle(&self, id: ProjectId, open: OpenProject) -> Project {
        Project {
            id,
            table: self.table.clone(),
            open,
        }
    }
}

/// One project this node is in.
#[derive(Clone)]
pub struct Project {
    id: ProjectId,
    table: ProjectsTable,
    open: OpenProject,
}

impl Project {
    pub fn id(&self) -> &ProjectId {
        &self.id
    }

    pub async fn rename(&self, name: String) -> anyhow::Result<()> {
        self.open.topic.publish(ProjectOp::Rename { name }).await
    }

    pub async fn tasks(&self) -> anyhow::Result<Vec<Task>> {
        self.table.tasks(&self.id).await
    }

    pub async fn add_task(&self, text: String) -> anyhow::Result<TaskId> {
        let task = TaskId(random_id());
        self.open
            .topic
            .publish(ProjectOp::SetTask {
                task: task.clone(),
                text,
            })
            .await?;
        Ok(task)
    }

    pub async fn update_task(&self, task: TaskId, text: String) -> anyhow::Result<()> {
        self.open
            .topic
            .publish(ProjectOp::SetTask { task, text })
            .await
    }

    pub async fn delete_task(&self, task: TaskId) -> anyhow::Result<()> {
        self.open
            .topic
            .publish(ProjectOp::DeleteTask { task })
            .await
    }

    pub fn events(
        &self,
    ) -> impl Stream<Item = Result<ProjectEvent, MissedEvents>> + Send + 'static + use<> {
        self.open.events.subscribe()
    }
}

struct ProjectReducer {
    project_id: ProjectId,
    table: ProjectsTable,
    projects_events: Events<ProjectsEvent>,
    events: Events<ProjectEvent>,
}

impl Reducer<ProjectOp> for ProjectReducer {
    async fn apply(
        &self,
        _topic: Topic<ProjectOp>,
        op: &ProjectOp,
        version: OpVersion,
    ) -> anyhow::Result<()> {
        let project_id = &self.project_id;
        match op {
            ProjectOp::Rename { name } => {
                if self.table.rename(project_id, name, &version).await? {
                    let project = self.table.summary(project_id).await?;
                    self.projects_events
                        .announce(ProjectsEvent::ProjectUpserted { project });
                }
            }
            ProjectOp::SetTask { task, text } => {
                if self
                    .table
                    .set_task(project_id, task, text, &version)
                    .await?
                {
                    self.events.announce(ProjectEvent::TaskUpserted {
                        task: Task {
                            id: task.clone(),
                            project_id: project_id.clone(),
                            text: text.clone(),
                        },
                    });
                }
            }
            ProjectOp::DeleteTask { task } => {
                if self.table.delete_task(project_id, task, &version).await? {
                    self.events.announce(ProjectEvent::TaskRemoved {
                        task_id: task.clone(),
                    });
                }
            }
        }
        Ok(())
    }
}

/// `joined` is local to this node and never synced. Deleted tasks stay as
/// tombstones, so a late `SetTask` cannot bring them back.
#[derive(Clone)]
struct ProjectsTable {
    pool: SqlitePool,
}

impl ProjectsTable {
    async fn create(pool: &SqlitePool) -> anyhow::Result<Self> {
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

    async fn joined(&self) -> anyhow::Result<Vec<ProjectSummary>> {
        let projects =
            sqlx::query_as("SELECT id, name FROM projects WHERE joined = 1 ORDER BY rowid")
                .fetch_all(&self.pool)
                .await?;
        Ok(projects)
    }

    async fn summary(&self, project_id: &ProjectId) -> anyhow::Result<ProjectSummary> {
        let project = sqlx::query_as("SELECT id, name FROM projects WHERE id = ?")
            .bind(&project_id.0)
            .fetch_one(&self.pool)
            .await?;
        Ok(project)
    }

    /// Returns whether this node was not in the project already.
    async fn join(&self, project_id: &ProjectId) -> anyhow::Result<bool> {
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

    /// Returns whether this node was in the project.
    async fn leave(&self, project_id: &ProjectId) -> anyhow::Result<bool> {
        let written = sqlx::query("UPDATE projects SET joined = 0 WHERE id = ? AND joined = 1")
            .bind(&project_id.0)
            .execute(&self.pool)
            .await?
            .rows_affected();
        Ok(written > 0)
    }

    /// Last writer wins. Returns whether this write was the last.
    async fn rename(
        &self,
        project_id: &ProjectId,
        name: &str,
        version: &OpVersion,
    ) -> anyhow::Result<bool> {
        let written = sqlx::query(
            "INSERT INTO projects (id, name, name_version) VALUES (?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET name = ?2, name_version = ?3
             WHERE ?3 > projects.name_version",
        )
        .bind(&project_id.0)
        .bind(name)
        .bind(version.as_str())
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(written > 0)
    }

    async fn tasks(&self, project_id: &ProjectId) -> anyhow::Result<Vec<Task>> {
        let tasks = sqlx::query_as(
            "SELECT id, project_id, text FROM tasks
             WHERE project_id = ? AND deleted = 0 ORDER BY created_version",
        )
        .bind(&project_id.0)
        .fetch_all(&self.pool)
        .await?;
        Ok(tasks)
    }

    /// Last writer wins. Returns whether this write was the last.
    async fn set_task(
        &self,
        project_id: &ProjectId,
        task: &TaskId,
        text: &str,
        version: &OpVersion,
    ) -> anyhow::Result<bool> {
        let written = sqlx::query(
            "INSERT INTO tasks (project_id, id, text, created_version, version) VALUES (?1, ?2, ?3, ?4, ?4)
             ON CONFLICT (project_id, id) DO UPDATE SET text = ?3, version = ?4
             WHERE tasks.deleted = 0 AND ?4 > tasks.version",
        )
        .bind(&project_id.0)
        .bind(&task.0)
        .bind(text)
        .bind(version.as_str())
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(written > 0)
    }

    /// Returns whether the task was there to delete.
    async fn delete_task(
        &self,
        project_id: &ProjectId,
        task: &TaskId,
        version: &OpVersion,
    ) -> anyhow::Result<bool> {
        let written = sqlx::query(
            "INSERT INTO tasks (project_id, id, text, created_version, version, deleted) VALUES (?1, ?2, '', ?3, ?3, 1)
             ON CONFLICT (project_id, id) DO UPDATE SET text = '', deleted = 1
             WHERE tasks.deleted = 0",
        )
        .bind(&project_id.0)
        .bind(&task.0)
        .bind(version.as_str())
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(written > 0)
    }
}
