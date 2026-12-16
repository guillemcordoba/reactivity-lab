//! GraphQL over Tauri IPC: one command runs a query or a mutation. Reads
//! stay current through the Tauri events in `events.rs`, not subscriptions.

use async_graphql::{Request, Response};
use projects_graphql::ProjectsSchema;
use tauri::State;

#[tauri::command]
pub async fn graphql(
    schema: State<'_, ProjectsSchema>,
    request: Request,
) -> Result<Response, String> {
    Ok(schema.execute(request).await)
}
