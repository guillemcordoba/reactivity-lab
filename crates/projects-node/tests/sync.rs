use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use futures::StreamExt;
use projects_node::profiles::{Profile, ProfileEvent};
use projects_node::projects::{ProjectEvent, ProjectHandle, ProjectsEvent};
use projects_node::{Node, NodeConfig};
use tempfile::TempDir;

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
async fn spawn_node(dir: &TempDir, network: &str) -> Arc<Node> {
    Node::spawn(NodeConfig {
        data_dir: dir.path().to_path_buf(),
        network: network.to_string(),
    })
    .await
    .unwrap()
}

fn profile(name: &str) -> Profile {
    Profile { name: name.into() }
}

async fn task_texts(project_handle: &ProjectHandle) -> Vec<String> {
    let tasks = project_handle.tasks().await.unwrap();
    tasks.into_iter().map(|task| task.text).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_write_is_readable_as_soon_as_it_returns() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "read-your-writes").await;
    let profiles_handle = node.profiles();
    assert_eq!(profiles_handle.my_profile().await.unwrap(), None);

    profiles_handle
        .set_my_profile(profile("Alice"))
        .await
        .unwrap();
    assert_eq!(
        profiles_handle.my_profile().await.unwrap(),
        Some(profile("Alice"))
    );

    let project_handle = node.create_project("Groceries".into()).await.unwrap();
    let all = node.projects().await.unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].name, "Groceries");

    let task = project_handle.add_task("Milk".into()).await.unwrap();
    assert_eq!(task_texts(&project_handle).await, ["Milk"]);

    project_handle
        .update_task(task.clone(), "Oat milk".into())
        .await
        .unwrap();
    assert_eq!(task_texts(&project_handle).await, ["Oat milk"]);

    project_handle.delete_task(task).await.unwrap();
    assert!(task_texts(&project_handle).await.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn each_handle_announces_its_own_events() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "events").await;
    let mut profile_events = node.profiles().events();
    let mut projects_events = node.projects_events();

    node.profiles()
        .set_my_profile(profile("Alice"))
        .await
        .unwrap();
    assert_eq!(
        profile_events.next().await,
        Some(Ok(ProfileEvent::ProfileSet {
            profile: profile("Alice")
        }))
    );

    let project_handle = node.create_project("Chores".into()).await.unwrap();
    let mut project_events = project_handle.events();
    let other_handle = node.create_project("Other".into()).await.unwrap();
    let mut other_events = other_handle.events();

    let task = project_handle.add_task("Laundry".into()).await.unwrap();
    other_handle.add_task("Elsewhere".into()).await.unwrap();
    project_handle.delete_task(task.clone()).await.unwrap();

    assert!(matches!(
        projects_events.next().await,
        Some(Ok(ProjectsEvent::ProjectUpserted { project })) if project.name.is_empty()
    ));
    assert!(matches!(
        projects_events.next().await,
        Some(Ok(ProjectsEvent::ProjectUpserted { project })) if project.name == "Chores"
    ));
    assert!(matches!(
        project_events.next().await,
        Some(Ok(ProjectEvent::TaskUpserted { task })) if task.text == "Laundry"
    ));
    assert_eq!(
        project_events.next().await,
        Some(Ok(ProjectEvent::TaskRemoved {
            project_id: project_handle.id().clone(),
            task_id: task
        }))
    );
    assert!(matches!(
        other_events.next().await,
        Some(Ok(ProjectEvent::TaskUpserted { task })) if task.text == "Elsewhere"
    ));
}

#[tokio::test(flavor = "multi_thread")]
async fn projects_are_reopened_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let project_id = {
        let node = spawn_node(&dir, "restart").await;
        node.profiles()
            .set_my_profile(profile("Alice"))
            .await
            .unwrap();
        let project_handle = node.create_project("Chores".into()).await.unwrap();
        project_handle.add_task("Laundry".into()).await.unwrap();
        project_handle.id().clone()
    };
    let node = spawn_node(&dir, "restart").await;
    assert_eq!(
        node.profiles().my_profile().await.unwrap(),
        Some(profile("Alice"))
    );
    let project_handle = node.project(project_id).await.unwrap();
    assert_eq!(task_texts(&project_handle).await, ["Laundry"]);

    project_handle.add_task("Dishes".into()).await.unwrap();
    assert_eq!(task_texts(&project_handle).await, ["Laundry", "Dishes"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_peer_joins_a_project_by_its_id() {
    let (dir_a, dir_b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let a = spawn_node(&dir_a, "join").await;
    let b = spawn_node(&dir_b, "join").await;

    a.profiles().set_my_profile(profile("Alice")).await.unwrap();
    let on_a = a.create_project("Shared".into()).await.unwrap();
    on_a.add_task("From A".into()).await.unwrap();
    assert!(b.projects().await.unwrap().is_empty());

    let on_b = b.join_project(on_a.id().clone()).await.unwrap();
    eventually("B to receive the name and A's task", || async {
        let all = b.projects().await.unwrap();
        (all[0].name == "Shared" && task_texts(&on_b).await == ["From A"]).then_some(())
    })
    .await;
    assert_eq!(b.profiles().my_profile().await.unwrap(), None);

    on_b.add_task("From B".into()).await.unwrap();
    eventually("A to receive B's task", || async {
        (task_texts(&on_a).await == ["From A", "From B"]).then_some(())
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn leaving_closes_the_project_and_rejoining_reopens_it() {
    let (dir_a, dir_b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let a = spawn_node(&dir_a, "leave").await;
    let b = spawn_node(&dir_b, "leave").await;

    let on_a = a.create_project("Shared".into()).await.unwrap();
    let project_id = on_a.id().clone();
    let on_b = b.join_project(project_id.clone()).await.unwrap();
    on_a.add_task("Before".into()).await.unwrap();
    eventually("B to receive the first task", || async {
        (task_texts(&on_b).await == ["Before"]).then_some(())
    })
    .await;

    b.leave_project(project_id.clone()).await.unwrap();
    assert!(b.projects().await.unwrap().is_empty());
    assert!(b.project(project_id.clone()).await.is_err());
    assert_eq!(a.projects().await.unwrap().len(), 1);

    on_a.add_task("While away".into()).await.unwrap();
    let on_b = b.join_project(project_id).await.unwrap();
    eventually("B to catch up after rejoining", || async {
        (task_texts(&on_b).await == ["Before", "While away"]).then_some(())
    })
    .await;
}
