use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use chat_node::chats::{ChatEvent, ChatHandle, ChatsEvent, MessageId};
use chat_node::profiles::{Profile, ProfileEvent};
use chat_node::{Node, NodeConfig};
use futures::StreamExt;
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

const EVERY_MESSAGE: u32 = 1000;

/// Oldest first, the way a chat shows them.
async fn texts(chat_handle: &ChatHandle) -> Vec<String> {
    page_texts(chat_handle, None, EVERY_MESSAGE)
        .await
        .into_iter()
        .rev()
        .collect()
}

/// Newest first, the way a page comes.
async fn page_texts(
    chat_handle: &ChatHandle,
    before: Option<&MessageId>,
    limit: u32,
) -> Vec<String> {
    let page = chat_handle.messages(before, limit).await.unwrap();
    page.into_iter().map(|message| message.text).collect()
}

async fn last_message_text(node: &Node) -> Vec<Option<String>> {
    let chats = node.chats().await.unwrap();
    chats
        .into_iter()
        .map(|chat| chat.last_message.map(|message| message.text))
        .collect()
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

    let chat_handle = node.create_chat("Groceries".into()).await.unwrap();
    let all = node.chats().await.unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].name, "Groceries");
    assert_eq!(all[0].last_message, None);

    let message = chat_handle.create_message("Milk?".into()).await.unwrap();
    assert_eq!(texts(&chat_handle).await, ["Milk?"]);
    assert_eq!(last_message_text(&node).await, [Some("Milk?".into())]);

    chat_handle
        .edit_message(message.clone(), "Oat milk?".into())
        .await
        .unwrap();
    assert_eq!(texts(&chat_handle).await, ["Oat milk?"]);
    let read_back = chat_handle.message(&message).await.unwrap().unwrap();
    assert_eq!(read_back.text, "Oat milk?");
    assert_eq!(last_message_text(&node).await, [Some("Oat milk?".into())]);

    chat_handle.delete_message(message.clone()).await.unwrap();
    assert!(texts(&chat_handle).await.is_empty());
    assert_eq!(chat_handle.message(&message).await.unwrap(), None);
    assert_eq!(last_message_text(&node).await, [None]);
}

#[tokio::test(flavor = "multi_thread")]
async fn pages_are_newest_first_and_anchored_to_a_message() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "paging").await;
    let chat_handle = node.create_chat("Busy".into()).await.unwrap();
    let mut ids = Vec::new();
    for n in 1..=25 {
        ids.push(chat_handle.create_message(format!("m{n}")).await.unwrap());
    }
    let numbered = |range: std::ops::RangeInclusive<usize>| -> Vec<String> {
        range.rev().map(|n| format!("m{n}")).collect()
    };

    let newest = chat_handle.messages(None, 20).await.unwrap();
    let newest_texts: Vec<String> = newest.iter().map(|message| message.text.clone()).collect();
    assert_eq!(newest_texts, numbered(6..=25));
    let cursor = newest.last().unwrap().id.clone();
    assert_eq!(
        page_texts(&chat_handle, Some(&cursor), 20).await,
        numbered(1..=5)
    );
    assert!(page_texts(&chat_handle, Some(&ids[0]), 20).await.is_empty());

    // A page stays the same when its cursor is deleted or a message arrives.
    chat_handle.delete_message(cursor.clone()).await.unwrap();
    chat_handle.create_message("m26".into()).await.unwrap();
    assert_eq!(
        page_texts(&chat_handle, Some(&cursor), 20).await,
        numbered(1..=5)
    );
    assert_eq!(page_texts(&chat_handle, None, 20).await, numbered(7..=26));

    let unknown = MessageId::from("not a message".to_string());
    assert!(
        page_texts(&chat_handle, Some(&unknown), 20)
            .await
            .is_empty()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_last_edit_wins_and_a_delete_is_final() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "edit").await;
    let chat_handle = node.create_chat("Edits".into()).await.unwrap();
    let message = chat_handle.create_message("first".into()).await.unwrap();
    chat_handle
        .edit_message(message.clone(), "second".into())
        .await
        .unwrap();
    chat_handle
        .edit_message(message.clone(), "third".into())
        .await
        .unwrap();
    assert_eq!(texts(&chat_handle).await, ["third"]);

    chat_handle.delete_message(message.clone()).await.unwrap();
    chat_handle
        .edit_message(message.clone(), "back?".into())
        .await
        .unwrap();
    assert!(texts(&chat_handle).await.is_empty());
    assert_eq!(chat_handle.message(&message).await.unwrap(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn each_handle_announces_its_own_events() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "events").await;
    let mut profile_events = node.profiles().events();
    let mut chats_events = node.chats_events();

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

    let chat_handle = node.create_chat("Chores".into()).await.unwrap();
    let mut chat_events = chat_handle.events();
    let other_handle = node.create_chat("Other".into()).await.unwrap();
    let mut other_events = other_handle.events();

    let message = chat_handle.create_message("Laundry".into()).await.unwrap();
    other_handle
        .create_message("Elsewhere".into())
        .await
        .unwrap();
    chat_handle
        .edit_message(message.clone(), "Dishes".into())
        .await
        .unwrap();
    chat_handle.delete_message(message.clone()).await.unwrap();

    assert!(matches!(
        chat_events.next().await,
        Some(Ok(ChatEvent::MessageCreated { message })) if message.text == "Laundry"
    ));
    assert!(matches!(
        chat_events.next().await,
        Some(Ok(ChatEvent::MessageEdited { message })) if message.text == "Dishes"
    ));
    assert_eq!(
        chat_events.next().await,
        Some(Ok(ChatEvent::MessageDeleted {
            chat_id: chat_handle.id().clone(),
            message_id: message
        }))
    );
    assert!(matches!(
        other_events.next().await,
        Some(Ok(ChatEvent::MessageCreated { message })) if message.text == "Elsewhere"
    ));

    let mut upserts = Vec::new();
    for _ in 0..8 {
        match chats_events.next().await {
            Some(Ok(ChatsEvent::ChatUpserted { chat })) => {
                upserts.push((chat.name, chat.last_message.map(|message| message.text)))
            }
            other => panic!("expected a chat upsert, got {other:?}"),
        }
    }
    let named = |name: &str, last: Option<&str>| (name.to_string(), last.map(String::from));
    assert_eq!(
        upserts,
        [
            named("", None),
            named("Chores", None),
            named("", None),
            named("Other", None),
            named("Chores", Some("Laundry")),
            named("Other", Some("Elsewhere")),
            named("Chores", Some("Dishes")),
            named("Chores", None),
        ]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn chats_are_reopened_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let chat_id = {
        let node = spawn_node(&dir, "restart").await;
        node.profiles()
            .set_my_profile(profile("Alice"))
            .await
            .unwrap();
        let chat_handle = node.create_chat("Chores".into()).await.unwrap();
        chat_handle.create_message("Laundry".into()).await.unwrap();
        chat_handle.id().clone()
    };
    let node = spawn_node(&dir, "restart").await;
    assert_eq!(
        node.profiles().my_profile().await.unwrap(),
        Some(profile("Alice"))
    );
    let chat_handle = node.chat(chat_id).await.unwrap();
    assert_eq!(texts(&chat_handle).await, ["Laundry"]);

    chat_handle.create_message("Dishes".into()).await.unwrap();
    assert_eq!(texts(&chat_handle).await, ["Laundry", "Dishes"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_peer_joins_a_chat_by_its_id_and_both_see_every_change() {
    let (dir_a, dir_b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let a = spawn_node(&dir_a, "join").await;
    let b = spawn_node(&dir_b, "join").await;

    a.profiles().set_my_profile(profile("Alice")).await.unwrap();
    let on_a = a.create_chat("Shared".into()).await.unwrap();
    let from_a = on_a.create_message("From A".into()).await.unwrap();
    assert!(b.chats().await.unwrap().is_empty());

    let on_b = b.join_chat(on_a.id().clone()).await.unwrap();
    eventually("B to receive the name and A's message", || async {
        let all = b.chats().await.unwrap();
        (all[0].name == "Shared" && texts(&on_b).await == ["From A"]).then_some(())
    })
    .await;
    assert_eq!(b.profiles().my_profile().await.unwrap(), None);

    let from_b = on_b.create_message("From B".into()).await.unwrap();
    on_b.edit_message(from_a, "From A, edited by B".into())
        .await
        .unwrap();
    eventually("A to receive B's message and edit", || async {
        (texts(&on_a).await == ["From A, edited by B", "From B"]).then_some(())
    })
    .await;

    on_a.delete_message(from_b).await.unwrap();
    eventually("B to receive A's delete", || async {
        (texts(&on_b).await == ["From A, edited by B"]).then_some(())
    })
    .await;
    assert_eq!(
        last_message_text(&b).await,
        [Some("From A, edited by B".into())]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_that_arrives_late_sorts_by_when_it_was_written() {
    let (dir_a, dir_b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let a = spawn_node(&dir_a, "late").await;
    let on_a = a.create_chat("Shared".into()).await.unwrap();
    on_a.create_message("first, on A".into()).await.unwrap();

    // B writes while on a network of its own, out of A's reach.
    {
        let b = spawn_node(&dir_b, "late-offline").await;
        let on_b = b.join_chat(on_a.id().clone()).await.unwrap();
        on_b.create_message("second, on B".into()).await.unwrap();
    }
    tokio::time::sleep(Duration::from_millis(10)).await;
    on_a.create_message("third, on A".into()).await.unwrap();

    let b = spawn_node(&dir_b, "late").await;
    let on_b = b.chat(on_a.id().clone()).await.unwrap();
    let in_order = ["first, on A", "second, on B", "third, on A"];
    eventually("A to place B's late message", || async {
        (texts(&on_a).await == in_order).then_some(())
    })
    .await;
    eventually("B to place A's messages", || async {
        (texts(&on_b).await == in_order).then_some(())
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn leaving_closes_the_chat_and_rejoining_reopens_it() {
    let (dir_a, dir_b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let a = spawn_node(&dir_a, "leave").await;
    let b = spawn_node(&dir_b, "leave").await;

    let on_a = a.create_chat("Shared".into()).await.unwrap();
    let chat_id = on_a.id().clone();
    let on_b = b.join_chat(chat_id.clone()).await.unwrap();
    on_a.create_message("Before".into()).await.unwrap();
    eventually("B to receive the first message", || async {
        (texts(&on_b).await == ["Before"]).then_some(())
    })
    .await;

    b.leave_chat(chat_id.clone()).await.unwrap();
    assert!(b.chats().await.unwrap().is_empty());
    assert!(b.chat(chat_id.clone()).await.is_err());
    assert_eq!(a.chats().await.unwrap().len(), 1);

    on_a.create_message("While away".into()).await.unwrap();
    let on_b = b.join_chat(chat_id).await.unwrap();
    eventually("B to catch up after rejoining", || async {
        (texts(&on_b).await == ["Before", "While away"]).then_some(())
    })
    .await;
}
