//! Projects and their tasks. Each project is a topic of its own, derived from
//! the project's id: a node opens it when it creates or joins the project,
//! reopens it at every start, and closes it when it leaves.

pub(crate) mod store;
pub(crate) mod topic;

use std::fmt;
use std::sync::Arc;

use futures::{Stream, StreamExt};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;

use self::topic::{ProjectOp, ProjectTopic};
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

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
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

impl Node {
    pub(crate) async fn reopen_joined_projects(&self) -> anyhow::Result<()> {
        for project in self.projects_store.joined().await? {
            self.project_topics.open(ProjectTopic(project.id)).await?;
        }
        Ok(())
    }

    /// The projects this node is in.
    pub async fn projects(&self) -> anyhow::Result<Vec<ProjectSummary>> {
        self.projects_store.joined().await
    }

    pub async fn create_project(self: &Arc<Self>, name: String) -> anyhow::Result<ProjectHandle> {
        let project_handle = self.join_project(ProjectId(random_id())).await?;
        project_handle.rename(name).await?;
        Ok(project_handle)
    }

    /// Starts syncing a project someone else created. Its name and tasks
    /// arrive once a peer that has them is found.
    pub async fn join_project(
        self: &Arc<Self>,
        project_id: ProjectId,
    ) -> anyhow::Result<ProjectHandle> {
        let topic = ProjectTopic(project_id);
        self.project_topics.open(topic.clone()).await?;
        self.projects_store.join(&topic.0).await?;
        Ok(self.project_handle(topic))
    }

    /// Stops syncing the project. It stays with every other node that is in it.
    pub async fn leave_project(&self, project_id: ProjectId) -> anyhow::Result<()> {
        let topic = ProjectTopic(project_id);
        self.project_topics.close(&topic).await?;
        self.projects_store.leave(&topic.0).await
    }

    /// Fails if this node is not in the project.
    pub async fn project(self: &Arc<Self>, project_id: ProjectId) -> anyhow::Result<ProjectHandle> {
        anyhow::ensure!(
            self.projects_store.is_joined(&project_id).await?,
            "not in project {project_id}"
        );
        Ok(self.project_handle(ProjectTopic(project_id)))
    }

    pub fn projects_events(&self) -> BroadcastStream<ProjectsEvent> {
        self.projects_store.projects_events()
    }

    fn project_handle(self: &Arc<Self>, topic: ProjectTopic) -> ProjectHandle {
        ProjectHandle {
            node: self.clone(),
            topic,
        }
    }
}

/// Reads and writes the topic of one project this node is in.
#[derive(Clone)]
pub struct ProjectHandle {
    node: Arc<Node>,
    topic: ProjectTopic,
}

impl ProjectHandle {
    pub fn id(&self) -> &ProjectId {
        &self.topic.0
    }

    pub async fn rename(&self, name: String) -> anyhow::Result<()> {
        self.publish(ProjectOp::Rename { name }).await
    }

    pub async fn tasks(&self) -> anyhow::Result<Vec<Task>> {
        self.node.projects_store.tasks(self.id()).await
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

    pub fn events(
        &self,
    ) -> impl Stream<Item = Result<ProjectEvent, BroadcastStreamRecvError>> + Send + 'static + use<>
    {
        let id = self.id().clone();
        self.node.projects_store.task_events().filter(move |event| {
            let in_this_project = match event {
                Ok(event) => event.project_id() == &id,
                Err(BroadcastStreamRecvError::Lagged(_)) => true,
            };
            std::future::ready(in_this_project)
        })
    }

    async fn publish(&self, op: ProjectOp) -> anyhow::Result<()> {
        self.node.project_topics.publish(&self.topic, op).await
    }
}
