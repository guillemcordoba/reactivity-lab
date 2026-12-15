use p2panda::operation::Header;

use super::ops::ProjectOp;
use super::table::ProjectsTable;
use super::{ProjectEvent, ProjectId, ProjectsEvent, TaskId};
use crate::events::Events;
use crate::reducer::Reducer;

pub(crate) struct ProjectReducer {
    pub(super) project_id: ProjectId,
    pub(super) table: ProjectsTable,
    pub(super) projects_events: Events<ProjectsEvent>,
    pub(super) task_events: Events<ProjectEvent>,
}

impl Reducer<ProjectOp> for ProjectReducer {
    async fn apply(&self, header: &Header, op: &ProjectOp) -> anyhow::Result<()> {
        let project_id = &self.project_id;
        let written = last_write_wins(header);
        match op {
            ProjectOp::Rename { name } => {
                if self.table.rename(project_id, name, &written).await? {
                    let project = self.table.summary(project_id).await?;
                    self.projects_events
                        .announce(ProjectsEvent::ProjectUpserted { project });
                }
            }
            ProjectOp::CreateTask { task, text } => {
                if self
                    .table
                    .create_task(project_id, task, text, &written)
                    .await?
                {
                    self.announce_task(task).await?;
                }
            }
            ProjectOp::UpdateTask { task, text } => {
                if self
                    .table
                    .update_task(project_id, task, text, &written)
                    .await?
                {
                    self.announce_task(task).await?;
                }
            }
            ProjectOp::DeleteTask { task } => {
                if self.table.delete_task(project_id, task, &written).await? {
                    self.task_events.announce(ProjectEvent::TaskRemoved {
                        project_id: project_id.clone(),
                        task_id: task.clone(),
                    });
                }
            }
        }
        Ok(())
    }
}

impl ProjectReducer {
    /// Announces the task as it is stored, which is not always what the
    /// operation said: an update can arrive before the create it follows.
    async fn announce_task(&self, task_id: &TaskId) -> anyhow::Result<()> {
        if let Some(task) = self.table.task(&self.project_id, task_id).await? {
            self.task_events
                .announce(ProjectEvent::TaskUpserted { task });
        }
        Ok(())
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
