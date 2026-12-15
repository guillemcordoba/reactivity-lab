use p2panda::operation::Header;
use serde::{Deserialize, Serialize};

use super::store::ProjectsStore;
use super::{ProjectId, TaskId};
use crate::topic::{Topic, derive_topic_id};

/// The topic of one project: its name and its tasks.
#[derive(Clone, Debug)]
pub(crate) struct ProjectTopic(pub(super) ProjectId);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) enum ProjectOp {
    Rename { name: String },
    CreateTask { task: TaskId, text: String },
    UpdateTask { task: TaskId, text: String },
    DeleteTask { task: TaskId },
}

impl Topic for ProjectTopic {
    type Op = ProjectOp;
    type Store = ProjectsStore;

    fn id(&self) -> p2panda::Topic {
        derive_topic_id(&[b"project:", self.0.0.as_bytes()])
    }

    async fn apply(
        &self,
        store: &ProjectsStore,
        header: &Header,
        op: &ProjectOp,
    ) -> anyhow::Result<()> {
        let Self(project_id) = self;
        let written = last_write_wins(header);
        match op {
            ProjectOp::Rename { name } => store.rename(project_id, name, &written).await,
            ProjectOp::CreateTask { task, text } => {
                store.create_task(project_id, task, text, &written).await
            }
            ProjectOp::UpdateTask { task, text } => {
                store.update_task(project_id, task, text, &written).await
            }
            ProjectOp::DeleteTask { task } => store.delete_task(project_id, task, &written).await,
        }
    }
}

/// A project's name and a task's text merge by last write wins: of two
/// concurrent writes, every node keeps the one with the later timestamp, the
/// operation's hash breaking ties. Creating a task cannot conflict, and a
/// delete always wins.
fn last_write_wins(header: &Header) -> String {
    let timestamp: u64 = header.extensions.timestamp().into();
    format!("{timestamp:020}-{}", header.hash())
}
