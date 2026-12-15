//! Projects and their tasks. Each project is a topic of its own, derived from
//! the project's id: a node opens it when it creates or joins the project,
//! reopens it at every start, and closes it when it leaves.

pub(crate) mod apply;
pub(crate) mod ops;
mod table;

use std::fmt;
use std::sync::Arc;

use futures::{Stream, StreamExt};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use self::apply::ProjectReducer;
use self::ops::{ProjectOp, project_topic};
use self::table::ProjectsTable;
use crate::events::{Events, MissedEvents};
use crate::node::Node;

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
    TaskUpserted {
        task: Task,
    },
    TaskRemoved {
        project_id: ProjectId,
        task_id: TaskId,
    },
}

impl ProjectEvent {
    fn project_id(&self) -> &ProjectId {
        match self {
            Self::TaskUpserted { task } => &task.project_id,
            Self::TaskRemoved { project_id, .. } => project_id,
        }
    }
}

/// The projects this node is in.
#[derive(Clone)]
pub struct Projects {
    node: Arc<Node>,
    table: ProjectsTable,
    events: Events<ProjectsEvent>,
    /// What happens inside every project this node is in.
    task_events: Events<ProjectEvent>,
}

impl Projects {
    pub(crate) async fn open(node: &Arc<Node>) -> anyhow::Result<Self> {
        let projects = Self {
            node: node.clone(),
            table: ProjectsTable::create(node.db()).await?,
            events: Events::new(),
            task_events: Events::new(),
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
        self.open_project(&project_id).await?;
        if self.table.join(&project_id).await? {
            let project = self.table.summary(&project_id).await?;
            self.events
                .announce(ProjectsEvent::ProjectUpserted { project });
        }
        Ok(self.handle(project_id))
    }

    /// Stops syncing the project. It stays with every other node that is in it.
    pub async fn leave_project(&self, project_id: ProjectId) -> anyhow::Result<()> {
        self.node.close_topic(project_topic(&project_id)).await?;
        if self.table.leave(&project_id).await? {
            self.events
                .announce(ProjectsEvent::ProjectRemoved { project_id });
        }
        Ok(())
    }

    /// Fails if this node is not in the project.
    pub async fn project(&self, project_id: ProjectId) -> anyhow::Result<Project> {
        anyhow::ensure!(
            self.table.is_joined(&project_id).await?,
            "not in project {project_id}"
        );
        Ok(self.handle(project_id))
    }

    pub fn events(
        &self,
    ) -> impl Stream<Item = Result<ProjectsEvent, MissedEvents>> + Send + 'static + use<> {
        self.events.subscribe()
    }

    async fn open_project(&self, project_id: &ProjectId) -> anyhow::Result<()> {
        let reducer = ProjectReducer {
            project_id: project_id.clone(),
            table: self.table.clone(),
            projects_events: self.events.clone(),
            task_events: self.task_events.clone(),
        };
        self.node
            .open_topic(project_topic(project_id), reducer)
            .await
    }

    fn handle(&self, id: ProjectId) -> Project {
        Project {
            id,
            node: self.node.clone(),
            table: self.table.clone(),
            task_events: self.task_events.clone(),
        }
    }
}

/// One project this node is in.
#[derive(Clone)]
pub struct Project {
    id: ProjectId,
    node: Arc<Node>,
    table: ProjectsTable,
    task_events: Events<ProjectEvent>,
}

impl Project {
    pub fn id(&self) -> &ProjectId {
        &self.id
    }

    pub async fn rename(&self, name: String) -> anyhow::Result<()> {
        self.publish(ProjectOp::Rename { name }).await
    }

    pub async fn tasks(&self) -> anyhow::Result<Vec<Task>> {
        self.table.tasks(&self.id).await
    }

    pub async fn add_task(&self, text: String) -> anyhow::Result<TaskId> {
        let task = TaskId(random_id());
        self.publish(ProjectOp::CreateTask {
            task: task.clone(),
            text,
        })
        .await?;
        Ok(task)
    }

    pub async fn update_task(&self, task: TaskId, text: String) -> anyhow::Result<()> {
        self.publish(ProjectOp::UpdateTask { task, text }).await
    }

    pub async fn delete_task(&self, task: TaskId) -> anyhow::Result<()> {
        self.publish(ProjectOp::DeleteTask { task }).await
    }

    /// What happens inside this project, picked out of what happens inside
    /// every project.
    pub fn events(
        &self,
    ) -> impl Stream<Item = Result<ProjectEvent, MissedEvents>> + Send + 'static + use<> {
        let id = self.id.clone();
        self.task_events.subscribe().filter(move |event| {
            let in_this_project = match event {
                Ok(event) => event.project_id() == &id,
                Err(MissedEvents) => true,
            };
            std::future::ready(in_this_project)
        })
    }

    async fn publish(&self, op: ProjectOp) -> anyhow::Result<()> {
        self.node.publish(project_topic(&self.id), op).await
    }
}
