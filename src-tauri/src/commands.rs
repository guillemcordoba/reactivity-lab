//! Thin adapters from the webview to the node's domain handles.

use tauri::State;
use todo_node::{Profile, Todo, TodoId, TodoNode};

type CommandResult<T> = Result<T, String>;

fn stringify(err: anyhow::Error) -> String {
    format!("{err:#}")
}

#[tauri::command]
pub async fn my_profile(node: State<'_, TodoNode>) -> CommandResult<Option<Profile>> {
    node.profiles().my_profile().await.map_err(stringify)
}

#[tauri::command]
pub async fn set_my_profile(node: State<'_, TodoNode>, profile: Profile) -> CommandResult<()> {
    node.profiles()
        .set_my_profile(profile)
        .await
        .map_err(stringify)
}

#[tauri::command]
pub async fn todos(node: State<'_, TodoNode>) -> CommandResult<Vec<Todo>> {
    node.todo_list().todos().await.map_err(stringify)
}

#[tauri::command]
pub async fn add_todo(node: State<'_, TodoNode>, text: String) -> CommandResult<TodoId> {
    node.todo_list().add_todo(text).await.map_err(stringify)
}

#[tauri::command]
pub async fn update_todo(
    node: State<'_, TodoNode>,
    todo_id: TodoId,
    text: String,
) -> CommandResult<()> {
    let todo_list = node.todo_list();
    todo_list
        .update_todo(todo_id, text)
        .await
        .map_err(stringify)
}

#[tauri::command]
pub async fn delete_todo(node: State<'_, TodoNode>, todo_id: TodoId) -> CommandResult<()> {
    node.todo_list()
        .delete_todo(todo_id)
        .await
        .map_err(stringify)
}
