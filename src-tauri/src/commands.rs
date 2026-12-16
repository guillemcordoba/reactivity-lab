//! Thin adapters from the webview to the node's domain handles. A write
//! returns what it wrote, read back from the node, so the frontend can show
//! it without waiting for the event that announces it.

use std::sync::Arc;

use anyhow::anyhow;
use projects_node::Node;
use projects_node::profiles::Profile;
use projects_node::projects::{ProjectHandle, ProjectId, ProjectSummary, Task, TaskId};
use tauri::State;

type CommandResult<T> = Result<T, String>;

fn stringify(err: anyhow::Error) -> String {
    format!("{err:#}")
}

/// A write is readable as soon as it returns, so this sees it.
async fn read_project(node: &Node, project_id: &ProjectId) -> anyhow::Result<ProjectSummary> {
    let projects = node.projects().await?;
    let project = projects
        .into_iter()
        .find(|project| &project.id == project_id);
    project.ok_or_else(|| anyhow!("not in project {project_id}"))
}

/// A write is readable as soon as it returns, so this sees it.
async fn read_task(project_handle: &ProjectHandle, task_id: &TaskId) -> anyhow::Result<Task> {
    let tasks = project_handle.tasks().await?;
    let task = tasks.into_iter().find(|task| &task.id == task_id);
    task.ok_or_else(|| anyhow!("no task {task_id:?}"))
}

#[tauri::command]
pub async fn my_profile(node: State<'_, Arc<Node>>) -> CommandResult<Option<Profile>> {
    node.profiles().my_profile().await.map_err(stringify)
}

#[tauri::command]
pub async fn set_my_profile(
    node: State<'_, Arc<Node>>,
    profile: Profile,
) -> CommandResult<Profile> {
    let profiles_handle = node.profiles();
    async {
        profiles_handle.set_my_profile(profile).await?;
        let profile = profiles_handle.my_profile().await?;
        profile.ok_or_else(|| anyhow!("the profile was set but cannot be read"))
    }
    .await
    .map_err(stringify)
}

#[tauri::command]
pub async fn projects(node: State<'_, Arc<Node>>) -> CommandResult<Vec<ProjectSummary>> {
    node.projects().await.map_err(stringify)
}

#[tauri::command]
pub async fn create_project(
    node: State<'_, Arc<Node>>,
    name: String,
) -> CommandResult<ProjectSummary> {
    async {
        let project_handle = node.create_project(name).await?;
        read_project(&node, project_handle.id()).await
    }
    .await
    .map_err(stringify)
}

/// The project's name is empty until a peer that has it is found.
#[tauri::command]
pub async fn join_project(
    node: State<'_, Arc<Node>>,
    project_id: ProjectId,
) -> CommandResult<ProjectSummary> {
    async {
        node.join_project(project_id.clone()).await?;
        read_project(&node, &project_id).await
    }
    .await
    .map_err(stringify)
}

/// Returns the id of the project left.
#[tauri::command]
pub async fn leave_project(
    node: State<'_, Arc<Node>>,
    project_id: ProjectId,
) -> CommandResult<ProjectId> {
    let left = node.leave_project(project_id.clone()).await;
    left.map_err(stringify)?;
    Ok(project_id)
}

#[tauri::command]
pub async fn rename_project(
    node: State<'_, Arc<Node>>,
    project_id: ProjectId,
    name: String,
) -> CommandResult<ProjectSummary> {
    async {
        node.project(project_id.clone()).await?.rename(name).await?;
        read_project(&node, &project_id).await
    }
    .await
    .map_err(stringify)
}

#[tauri::command]
pub async fn tasks(node: State<'_, Arc<Node>>, project_id: ProjectId) -> CommandResult<Vec<Task>> {
    let project_handle = node.project(project_id).await;
    project_handle
        .map_err(stringify)?
        .tasks()
        .await
        .map_err(stringify)
}

/// One task as this node has it now, `None` if there is no such task (or it
/// was deleted).
#[tauri::command]
pub async fn task(
    node: State<'_, Arc<Node>>,
    project_id: ProjectId,
    task_id: TaskId,
) -> CommandResult<Option<Task>> {
    let project_handle = node.project(project_id).await.map_err(stringify)?;
    let tasks = project_handle.tasks().await.map_err(stringify)?;
    Ok(tasks.into_iter().find(|task| task.id == task_id))
}
#[tauri::command]
pub async fn add_task(
    node: State<'_, Arc<Node>>,
    project_id: ProjectId,
    text: String,
) -> CommandResult<Task> {
    async {
        let project_handle = node.project(project_id).await?;
        let task_id = project_handle.add_task(text).await?;
        read_task(&project_handle, &task_id).await
    }
    .await
    .map_err(stringify)
}

#[tauri::command]
pub async fn update_task(
    node: State<'_, Arc<Node>>,
    project_id: ProjectId,
    task_id: TaskId,
    text: String,
) -> CommandResult<Task> {
    async {
        let project_handle = node.project(project_id).await?;
        project_handle.update_task(task_id.clone(), text).await?;
        read_task(&project_handle, &task_id).await
    }
    .await
    .map_err(stringify)
}

/// Returns the id of the task deleted.
#[tauri::command]
pub async fn delete_task(
    node: State<'_, Arc<Node>>,
    project_id: ProjectId,
    task_id: TaskId,
) -> CommandResult<TaskId> {
    async {
        let project_handle = node.project(project_id).await?;
        project_handle.delete_task(task_id.clone()).await?;
        Ok(task_id)
    }
    .await
    .map_err(stringify)
}
