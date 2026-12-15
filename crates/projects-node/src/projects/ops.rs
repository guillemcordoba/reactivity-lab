//! What goes on the wire for a project topic.

use serde::{Deserialize, Serialize};

use super::{ProjectId, TaskId};
use crate::topic::Topic;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) enum ProjectOp {
    Rename { name: String },
    CreateTask { task: TaskId, text: String },
    UpdateTask { task: TaskId, text: String },
    DeleteTask { task: TaskId },
}

pub(super) fn project_topic(project_id: &ProjectId) -> Topic<ProjectOp> {
    Topic::derive(&[b"project:", project_id.0.as_bytes()])
}
