//! Forwards the domain handles' events to the webview as Tauri events, one
//! event name per handle.

use std::collections::HashMap;
use std::sync::Arc;

use chat_node::Node;
use chat_node::chats::{ChatId, ChatsEvent};
use futures::{Stream, StreamExt};
use serde::Serialize;
use tauri::async_runtime::JoinHandle;
use tauri::{AppHandle, Emitter};
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;

const PROFILES: &str = "profiles";
const CHATS: &str = "chats";

fn chat_handle(chat_id: &ChatId) -> String {
    format!("chat:{chat_id}")
}

/// Emits a handle's event under the handle's own name. Events are assumed
/// not to be lost: a handle that falls behind only logs it.
fn emit<E: Serialize + Clone>(
    app: &AppHandle,
    handle: &str,
    event: Result<E, BroadcastStreamRecvError>,
) {
    let event = match event {
        Ok(event) => event,
        Err(BroadcastStreamRecvError::Lagged(missed)) => {
            return tracing::error!(handle, missed, "events were dropped");
        }
    };
    if let Err(err) = app.emit(handle, event) {
        tracing::error!(%err, handle, "failed to emit event");
    }
}

async fn forward<E: Serialize + Clone>(
    app: AppHandle,
    handle: String,
    events: impl Stream<Item = Result<E, BroadcastStreamRecvError>>,
) {
    let mut events = std::pin::pin!(events);
    while let Some(event) = events.next().await {
        emit(&app, &handle, event);
    }
}

/// Tauri events go to every listener, so the backend cannot tell which
/// chats the webview is looking at: it forwards the events of every
/// chat this node is in, from when it joins until it leaves.
struct ChatForwarders {
    app: AppHandle,
    node: Arc<Node>,
    forwarding: HashMap<ChatId, JoinHandle<()>>,
}

impl ChatForwarders {
    async fn start(&mut self, chat_id: ChatId) {
        if self.forwarding.contains_key(&chat_id) {
            return;
        }
        let chat = match self.node.chat(chat_id.clone()).await {
            Ok(chat) => chat,
            Err(err) => return tracing::error!(%err, "failed to forward chat events"),
        };
        let forwarder = tauri::async_runtime::spawn(forward(
            self.app.clone(),
            chat_handle(&chat_id),
            chat.events(),
        ));
        self.forwarding.insert(chat_id, forwarder);
    }

    fn stop(&mut self, chat_id: &ChatId) {
        if let Some(forwarder) = self.forwarding.remove(chat_id) {
            forwarder.abort();
        }
    }
}

async fn forward_chats_events(app: AppHandle, node: Arc<Node>) -> anyhow::Result<()> {
    let mut events = node.chats_events();
    let mut forwarders = ChatForwarders {
        app: app.clone(),
        node: node.clone(),
        forwarding: HashMap::new(),
    };
    for chat in node.chats().await? {
        forwarders.start(chat.id).await;
    }

    while let Some(event) = events.next().await {
        match &event {
            Ok(ChatsEvent::ChatUpserted { chat }) => forwarders.start(chat.id.clone()).await,
            Ok(ChatsEvent::ChatRemoved { chat_id }) => forwarders.stop(chat_id),
            Err(BroadcastStreamRecvError::Lagged(_)) => {}
        }
        emit(&app, CHATS, event);
    }
    Ok(())
}

pub fn forward_all_events(app: &AppHandle, node: &Arc<Node>) {
    tauri::async_runtime::spawn(forward(
        app.clone(),
        PROFILES.to_string(),
        node.profiles().events(),
    ));
    let (app, node) = (app.clone(), node.clone());
    tauri::async_runtime::spawn(async move {
        if let Err(err) = forward_chats_events(app, node).await {
            tracing::error!(%err, "stopped forwarding chat events");
        }
    });
}
