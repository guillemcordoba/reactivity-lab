//! Thin adapters from the webview to the node's domain handles.

use projects_node::ProjectsNode;
use projects_node::profiles::Profile;
use projects_node::projects::{ProjectId, ProjectSummary, Task, TaskId};
use tauri::State;

type CommandResult<T> = Result<T, String>;

fn stringify(err: anyhow::Error) -> String {
    format!("{err:#}")
}

#[tauri::command]
pub async fn my_profile(node: State<'_, ProjectsNode>) -> CommandResult<Option<Profile>> {
    node.profiles().my_profile().await.map_err(stringify)
}

#[tauri::command]
pub async fn set_my_profile(node: State<'_, ProjectsNode>, profile: Profile) -> CommandResult<()> {
    let profiles = node.profiles();
    profiles.set_my_profile(profile).await.map_err(stringify)
}

#[tauri::command]
pub async fn projects(node: State<'_, ProjectsNode>) -> CommandResult<Vec<ProjectSummary>> {
    node.projects().all().await.map_err(stringify)
}

#[tauri::command]
pub async fn create_project(
    node: State<'_, ProjectsNode>,
    name: String,
) -> CommandResult<ProjectId> {
    let project = node.projects().create_project(name).await;
    Ok(project.map_err(stringify)?.id().clone())
}

#[tauri::command]
pub async fn join_project(
    node: State<'_, ProjectsNode>,
    project_id: ProjectId,
) -> CommandResult<()> {
    let joined = node.projects().join_project(project_id).await;
    joined.map(|_project| ()).map_err(stringify)
}

#[tauri::command]
pub async fn leave_project(
    node: State<'_, ProjectsNode>,
    project_id: ProjectId,
) -> CommandResult<()> {
    let projects = node.projects();
    projects.leave_project(project_id).await.map_err(stringify)
}

#[tauri::command]
pub async fn rename_project(
    node: State<'_, ProjectsNode>,
    project_id: ProjectId,
    name: String,
) -> CommandResult<()> {
    let project = node.projects().project(project_id).await;
    project
        .map_err(stringify)?
        .rename(name)
        .await
        .map_err(stringify)
}

#[tauri::command]
pub async fn tasks(
    node: State<'_, ProjectsNode>,
    project_id: ProjectId,
) -> CommandResult<Vec<Task>> {
    let project = node.projects().project(project_id).await;
    project.map_err(stringify)?.tasks().await.map_err(stringify)
}

#[tauri::command]
pub async fn add_task(
    node: State<'_, ProjectsNode>,
    project_id: ProjectId,
    text: String,
) -> CommandResult<TaskId> {
    let project = node.projects().project(project_id).await;
    project
        .map_err(stringify)?
        .add_task(text)
        .await
        .map_err(stringify)
}

#[tauri::command]
pub async fn update_task(
    node: State<'_, ProjectsNode>,
    project_id: ProjectId,
    task_id: TaskId,
    text: String,
) -> CommandResult<()> {
    let project = node
        .projects()
        .project(project_id)
        .await
        .map_err(stringify)?;
    project.update_task(task_id, text).await.map_err(stringify)
}

#[tauri::command]
pub async fn delete_task(
    node: State<'_, ProjectsNode>,
    project_id: ProjectId,
    task_id: TaskId,
) -> CommandResult<()> {
    let project = node
        .projects()
        .project(project_id)
        .await
        .map_err(stringify)?;
    project.delete_task(task_id).await.map_err(stringify)
}
