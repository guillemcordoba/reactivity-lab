use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use chat_node::chats::{ChatEvent, ChatHandle, ChatsEvent, MessageId, MessagesPage, SortKey};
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
async fn page_texts(chat_handle: &ChatHandle, to: Option<SortKey>, limit: u32) -> Vec<String> {
    texts_of(&chat_handle.messages(None, to, Some(limit)).await.unwrap())
}

fn texts_of(page: &MessagesPage) -> Vec<String> {
    page.messages
        .iter()
        .map(|message| message.text.clone())
        .collect()
}

/// `m{n}` for each `n`, newest first.
fn numbered(range: std::ops::RangeInclusive<usize>) -> Vec<String> {
    range.rev().map(|n| format!("m{n}")).collect()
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
async fn the_newest_page_is_open_ended_and_starts_at_its_oldest_message() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "newest-page").await;
    let chat_handle = node.create_chat("Busy".into()).await.unwrap();
    for n in 1..=25 {
        chat_handle.create_message(format!("m{n}")).await.unwrap();
    }

    let newest = chat_handle.messages(None, None, Some(20)).await.unwrap();
    assert_eq!(texts_of(&newest), numbered(6..=25));
    assert_eq!(newest.to, None);
    assert_eq!(newest.from.as_ref(), Some(&newest.messages[19].sort_key));
}

#[tokio::test(flavor = "multi_thread")]
async fn pages_read_one_after_the_other_tile_the_chat() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "tiling").await;
    let chat_handle = node.create_chat("Busy".into()).await.unwrap();
    for n in 1..=25 {
        chat_handle.create_message(format!("m{n}")).await.unwrap();
    }

    let mut pages = vec![chat_handle.messages(None, None, Some(10)).await.unwrap()];
    while let Some(from) = pages.last().unwrap().from.clone() {
        let older = chat_handle
            .messages(None, Some(from.clone()), Some(10))
            .await
            .unwrap();
        assert_eq!(older.to, Some(from), "each page ends where the last starts");
        pages.push(older);
    }
    let every: Vec<String> = pages.iter().flat_map(texts_of).collect();
    assert_eq!(every, numbered(1..=25), "no gaps and no overlaps");
    let sizes: Vec<usize> = pages.iter().map(|page| page.messages.len()).collect();
    assert_eq!(sizes, [10, 10, 5]);
}

#[tokio::test(flavor = "multi_thread")]
async fn pages_read_forwards_tile_the_chat_too() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "forwards").await;
    let chat_handle = node.create_chat("Busy".into()).await.unwrap();
    for n in 1..=25 {
        chat_handle.create_message(format!("m{n}")).await.unwrap();
    }
    let oldest = chat_handle.messages(None, None, None).await.unwrap();
    let first = oldest.messages.last().unwrap().sort_key.clone();

    let mut pages = vec![
        chat_handle
            .messages(Some(first.clone()), None, Some(10))
            .await
            .unwrap(),
    ];
    assert_eq!(pages[0].from, Some(first));
    while let Some(to) = pages.last().unwrap().to.clone() {
        let newer = chat_handle
            .messages(Some(to.clone()), None, Some(10))
            .await
            .unwrap();
        assert_eq!(newer.from, Some(to), "each page starts where the last ends");
        pages.push(newer);
    }
    // Newest first within a page, the pages oldest first.
    let every: Vec<String> = pages.iter().rev().flat_map(texts_of).collect();
    assert_eq!(every, numbered(1..=25), "no gaps and no overlaps");
    let sizes: Vec<usize> = pages.iter().map(|page| page.messages.len()).collect();
    assert_eq!(sizes, [10, 10, 5]);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_exact_range_reads_what_its_bounds_say() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "exact").await;
    let chat_handle = node.create_chat("Busy".into()).await.unwrap();
    for n in 1..=25 {
        chat_handle.create_message(format!("m{n}")).await.unwrap();
    }
    let newest = chat_handle.messages(None, None, Some(10)).await.unwrap();
    let middle = chat_handle
        .messages(None, newest.from.clone(), Some(10))
        .await
        .unwrap();
    let again = chat_handle
        .messages(middle.from.clone(), middle.to.clone(), None)
        .await
        .unwrap();
    assert_eq!(again, middle);
    let all = chat_handle.messages(None, None, None).await.unwrap();
    assert_eq!((all.from, all.to, all.messages.len()), (None, None, 25));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_that_reaches_either_end_of_the_chat_is_open_there() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "start-of-chat").await;
    let chat_handle = node.create_chat("Quiet".into()).await.unwrap();
    assert_eq!(
        chat_handle.messages(None, None, Some(10)).await.unwrap(),
        MessagesPage {
            from: None,
            to: None,
            messages: Vec::new()
        }
    );
    for n in 1..=10 {
        chat_handle.create_message(format!("m{n}")).await.unwrap();
    }
    // Full, so older messages may exist: the next page says there are none.
    let full = chat_handle.messages(None, None, Some(10)).await.unwrap();
    assert!(full.from.is_some());
    let next = chat_handle
        .messages(None, full.from, Some(10))
        .await
        .unwrap();
    assert_eq!((next.from, next.messages.len()), (None, 0));

    let short = chat_handle.messages(None, None, Some(20)).await.unwrap();
    assert_eq!((short.from, short.messages.len()), (None, 10));

    // Forwards, a page that reaches the newest message has no end.
    let first = short.messages.last().unwrap().sort_key.clone();
    let to_the_end = chat_handle
        .messages(Some(first), None, Some(20))
        .await
        .unwrap();
    assert_eq!((to_the_end.to, to_the_end.messages.len()), (None, 10));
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

    // Paged one at a time before B's message arrives: [third, ) and [first, third).
    let newest = on_a.messages(None, None, Some(1)).await.unwrap();
    let older = on_a
        .messages(None, newest.from.clone(), Some(1))
        .await
        .unwrap();
    assert_eq!(texts_of(&older), ["first, on A"]);

    let b = spawn_node(&dir_b, "late").await;
    let on_b = b.chat(on_a.id().clone()).await.unwrap();
    let in_order = ["first, on A", "second, on B", "third, on A"];
    eventually("A to place B's late message", || async {
        (texts(&on_a).await == in_order).then_some(())
    })
    .await;
    // It lands inside the older range: reading exactly that range again
    // now holds it.
    let again = on_a
        .messages(older.from.clone(), older.to.clone(), None)
        .await
        .unwrap();
    assert_eq!((&again.from, &again.to), (&older.from, &older.to));
    assert_eq!(texts_of(&again), ["second, on B", "first, on A"]);
    let late = &again.messages[0].sort_key;
    assert!(older.from.as_ref() < Some(late) && Some(late) < older.to.as_ref());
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

#[tokio::test(flavor = "multi_thread")]
async fn a_page_of_refs_covers_the_same_range_as_a_page_of_messages() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "refs").await;
    let chat_handle = node.create_chat("Busy".into()).await.unwrap();
    for n in 1..=15 {
        chat_handle.create_message(format!("m{n}")).await.unwrap();
    }
    for to in [
        None,
        chat_handle
            .messages(None, None, Some(10))
            .await
            .unwrap()
            .from,
    ] {
        let page = chat_handle
            .messages(None, to.clone(), Some(10))
            .await
            .unwrap();
        let refs = chat_handle.message_page(None, to, Some(10)).await.unwrap();
        assert_eq!((&refs.from, &refs.to), (&page.from, &page.to));
        let ids: Vec<&MessageId> = refs.refs.iter().map(|r| &r.id).collect();
        let keys: Vec<&SortKey> = refs.refs.iter().map(|r| &r.sort_key).collect();
        assert_eq!(ids, page.messages.iter().map(|m| &m.id).collect::<Vec<_>>());
        assert_eq!(
            keys,
            page.messages
                .iter()
                .map(|m| &m.sort_key)
                .collect::<Vec<_>>()
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn messages_are_read_by_id_across_chats() {
    let dir = tempfile::tempdir().unwrap();
    let node = spawn_node(&dir, "by-id").await;
    let chores = node.create_chat("Chores".into()).await.unwrap();
    let groceries = node.create_chat("Groceries".into()).await.unwrap();
    let laundry = chores.create_message("Laundry".into()).await.unwrap();
    let milk = groceries.create_message("Milk".into()).await.unwrap();
    let gone = groceries.create_message("Gone".into()).await.unwrap();
    groceries.delete_message(gone.clone()).await.unwrap();
    let unknown = MessageId::from("not a message".to_string());

    let mut texts: Vec<String> = node
        .messages(&[laundry.clone(), milk.clone(), milk, gone, unknown])
        .await
        .unwrap()
        .into_iter()
        .map(|message| message.text)
        .collect();
    texts.sort();
    assert_eq!(texts, ["Laundry", "Milk"]);

    node.leave_chat(chores.id().clone()).await.unwrap();
    assert!(node.messages(&[laundry]).await.unwrap().is_empty());
}
