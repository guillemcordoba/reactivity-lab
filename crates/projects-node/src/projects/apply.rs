use p2panda::operation::Header;

use super::ops::ProjectOp;
use super::table::ProjectsTable;
use super::{ProjectEvent, ProjectId, ProjectsEvent, TaskId};
use crate::events::Events;
use crate::reducer::{Reducer, write_order};

pub(crate) struct ProjectReducer {
    pub(super) project_id: ProjectId,
    pub(super) table: ProjectsTable,
    pub(super) projects_events: Events<ProjectsEvent>,
    pub(super) events: Events<ProjectEvent>,
}

impl Reducer<ProjectOp> for ProjectReducer {
    async fn apply(&self, header: &Header, op: &ProjectOp) -> anyhow::Result<()> {
        let project_id = &self.project_id;
        let written = write_order(header);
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
                    self.events.announce(ProjectEvent::TaskRemoved {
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
            self.events.announce(ProjectEvent::TaskUpserted { task });
        }
        Ok(())
    }
}
