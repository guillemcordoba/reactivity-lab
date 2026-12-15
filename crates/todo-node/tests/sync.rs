use std::future::Future;
use std::time::Duration;

use futures::StreamExt;
use tempfile::TempDir;
use todo_node::{NodeConfig, Profile, ProfileEvent, TodoListEvent, TodoNode};

async fn eventually<T, F, Fut>(what: &str, mut probe: F) -> T
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Option<T>>,
{
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(value) = probe().await {
            return value;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "timed out waiting for {what}"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Tests run at once on one machine: a network each keeps their nodes apart.
async fn spawn_node(dir: &TempDir, network: &str) -> TodoNode {
    TodoNode::spawn(NodeConfig {
        data_dir: dir.path().to_path_buf(),
        network: network.to_string(),
    })
    .await
    .unwrap()
}

fn profile(name: &str) -> Profile {
    Profile { name: name.into() }
}

#[tokio::test(flavor = "multi_thread")]
async fn profile_is_created_then_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "profile").await;
    let profiles = node.profiles();
    let mut events = profiles.events();
    assert_eq!(profiles.my_profile().await.unwrap(), None);

    profiles.set_my_profile(profile("Alice")).await.unwrap();
    assert_eq!(
        events.next().await,
        Some(Ok(ProfileEvent::ProfileSet {
            profile: profile("Alice")
        }))
    );
    assert_eq!(profiles.my_profile().await.unwrap(), Some(profile("Alice")));

    profiles.set_my_profile(profile("Alice B")).await.unwrap();
    events.next().await;
    assert_eq!(
        profiles.my_profile().await.unwrap(),
        Some(profile("Alice B"))
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn todos_are_projected_and_announced() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "todos").await;
    let todo_list = node.todo_list();
    let mut events = todo_list.events();

    let todo = todo_list.add_todo("Milk".into()).await.unwrap();
    todo_list
        .update_todo(todo.clone(), "Oat milk".into())
        .await
        .unwrap();
    todo_list.delete_todo(todo.clone()).await.unwrap();

    let mut seen = Vec::new();
    while seen.len() < 3 {
        seen.push(events.next().await.unwrap().unwrap());
    }
    assert!(matches!(&seen[1], TodoListEvent::TodoUpserted { todo } if todo.text == "Oat milk"));
    assert_eq!(seen[2], TodoListEvent::TodoRemoved { todo_id: todo });
    assert!(todo_list.todos().await.unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn projection_survives_restart() {
    let dir = tempfile::tempdir().unwrap();
    {
        let node = spawn_node(&dir, "restart").await;
        node.profiles()
            .set_my_profile(profile("Alice"))
            .await
            .unwrap();
        node.todo_list().add_todo("Laundry".into()).await.unwrap();
        eventually("both projected", || async {
            let has_profile = node.profiles().my_profile().await.unwrap().is_some();
            let has_todo = !node.todo_list().todos().await.unwrap().is_empty();
            (has_profile && has_todo).then_some(())
        })
        .await;
    }
    let node = spawn_node(&dir, "restart").await;
    assert_eq!(
        node.profiles().my_profile().await.unwrap(),
        Some(profile("Alice"))
    );
    assert_eq!(node.todo_list().todos().await.unwrap()[0].text, "Laundry");
}

#[tokio::test(flavor = "multi_thread")]
async fn two_nodes_share_todos_but_not_profiles() {
    let (dir_a, dir_b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let a = spawn_node(&dir_a, "two-nodes").await;
    let b = spawn_node(&dir_b, "two-nodes").await;

    a.profiles().set_my_profile(profile("Alice")).await.unwrap();
    a.todo_list().add_todo("From A".into()).await.unwrap();

    eventually("B to receive A's todo", || async {
        let todos = b.todo_list().todos().await.unwrap();
        todos.iter().any(|todo| todo.text == "From A").then_some(())
    })
    .await;
    assert_eq!(b.profiles().my_profile().await.unwrap(), None);

    b.todo_list().add_todo("From B".into()).await.unwrap();
    eventually("A to receive B's todo", || async {
        let todos = a.todo_list().todos().await.unwrap();
        todos.iter().any(|todo| todo.text == "From B").then_some(())
    })
    .await;
}
