use std::sync::Arc;

use async_graphql::{Request, Variables};
use projects_graphql::{ProjectsSchema, build_schema, sdl};
use projects_node::{Node, NodeConfig};
use serde_json::{Value, json};
use tempfile::TempDir;

const SCHEMA_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/schema.graphql");

/// The frontend generates its types from `schema.graphql`. Run with
/// `UPDATE_SCHEMA=1` to rewrite it after changing the schema.
#[test]
fn schema_file_is_up_to_date() {
    let sdl = sdl();
    if std::env::var_os("UPDATE_SCHEMA").is_some() {
        std::fs::write(SCHEMA_FILE, &sdl).unwrap();
    }
    let on_disk = std::fs::read_to_string(SCHEMA_FILE).unwrap_or_default();
    assert!(
        on_disk == sdl,
        "schema.graphql is stale: run `UPDATE_SCHEMA=1 cargo test -p projects-graphql`"
    );
}

/// Tests run at once on one machine: a network each keeps their nodes apart.
async fn spawn_schema(dir: &TempDir, network: &str) -> ProjectsSchema {
    let node: Arc<Node> = Node::spawn(NodeConfig {
        data_dir: dir.path().to_path_buf(),
        network: network.to_string(),
    })
    .await
    .unwrap();
    build_schema(node)
}

async fn execute(schema: &ProjectsSchema, query: &str, variables: Value) -> Value {
    let request = Request::new(query).variables(Variables::from_json(variables));
    let response = schema.execute(request).await;
    assert!(response.errors.is_empty(), "{:?}", response.errors);
    response.data.into_json().unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mutation_returns_what_it_wrote() {
    let dir = tempfile::tempdir().unwrap();
    let schema = spawn_schema(&dir, "graphql-read-your-writes").await;

    let profile = execute(&schema, "{ myProfile { name } }", json!({})).await;
    assert_eq!(profile, json!({ "myProfile": null }));

    let set_profile =
        "mutation($name: String!) { setMyProfile(profile: { name: $name }) { name } }";
    let set = execute(&schema, set_profile, json!({ "name": "Alice" })).await;
    assert_eq!(set, json!({ "setMyProfile": { "name": "Alice" } }));

    let created = execute(
        &schema,
        "mutation { createProject(name: \"Groceries\") { id name } }",
        json!({}),
    )
    .await;
    assert_eq!(created["createProject"]["name"], "Groceries");
    let project_id = created["createProject"]["id"].clone();

    let add_task =
        "mutation($projectId: ID!) { addTask(projectId: $projectId, text: \"Milk\") { id text } }";
    let added = execute(&schema, add_task, json!({ "projectId": project_id })).await;
    assert_eq!(added["addTask"]["text"], "Milk");
    let task_id = added["addTask"]["id"].clone();

    let delete_task = "mutation($projectId: ID!, $taskId: ID!) { \
                       deleteTask(projectId: $projectId, taskId: $taskId) }";
    let ids = json!({ "projectId": project_id, "taskId": task_id });
    let deleted = execute(&schema, delete_task, ids).await;
    assert_eq!(deleted["deleteTask"], task_id);

    let read = "query($projectId: ID!) { projects { name } tasks(projectId: $projectId) { text } }";
    let read = execute(&schema, read, json!({ "projectId": project_id })).await;
    assert_eq!(
        read,
        json!({ "projects": [{ "name": "Groceries" }], "tasks": [] })
    );
}
