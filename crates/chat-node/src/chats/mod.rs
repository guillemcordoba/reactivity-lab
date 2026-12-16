//! Chats and their messages. Each chat is a topic of its own, derived from
//! the chat's id: a node opens it when it creates or joins the chat, reopens
//! it at every start, and closes it when it leaves.

pub(crate) mod store;
pub(crate) mod topic;

use std::fmt;
use std::sync::Arc;

use futures::{Stream, StreamExt};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;

use self::topic::{ChatOp, ChatTopic};
use crate::node::Node;

fn random_id() -> String {
    let bytes: [u8; 16] = rand::rng().random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChatId(String);

impl From<String> for ChatId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl fmt::Display for ChatId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MessageId(String);

impl From<String> for MessageId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatSummary {
    pub id: ChatId,
    pub name: String,
    /// What a chat list shows and sorts by, so it needs no read per chat.
    pub last_message: Option<Message>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    #[sqlx(try_from = "String")]
    pub id: MessageId,
    #[sqlx(try_from = "String")]
    pub chat_id: ChatId,
    pub text: String,
    /// Orders messages the same way on every node, wherever they came from
    /// and whenever they arrived: compare it as a string.
    pub sort_key: String,
}

/// Which chats this node is in, what they are called and their last message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ChatsEvent {
    ChatUpserted { chat: ChatSummary },
    ChatRemoved { chat_id: ChatId },
}

/// What happens inside one chat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ChatEvent {
    MessageCreated {
        message: Message,
    },
    MessageEdited {
        message: Message,
    },
    MessageDeleted {
        chat_id: ChatId,
        message_id: MessageId,
    },
}

impl ChatEvent {
    fn chat_id(&self) -> &ChatId {
        match self {
            Self::MessageCreated { message } | Self::MessageEdited { message } => &message.chat_id,
            Self::MessageDeleted { chat_id, .. } => chat_id,
        }
    }
}

impl Node {
    pub(crate) async fn reopen_joined_chats(&self) -> anyhow::Result<()> {
        for chat in self.chats_store.joined().await? {
            self.chat_topics.open(ChatTopic(chat.id)).await?;
        }
        Ok(())
    }

    /// The chats this node is in, in the order it joined them.
    pub async fn chats(&self) -> anyhow::Result<Vec<ChatSummary>> {
        self.chats_store.joined().await
    }

    pub async fn create_chat(self: &Arc<Self>, name: String) -> anyhow::Result<ChatHandle> {
        let chat_handle = self.join_chat(ChatId(random_id())).await?;
        chat_handle.rename(name).await?;
        Ok(chat_handle)
    }

    /// Starts syncing a chat someone else created. Its name and messages
    /// arrive once a peer that has them is found.
    pub async fn join_chat(self: &Arc<Self>, chat_id: ChatId) -> anyhow::Result<ChatHandle> {
        let topic = ChatTopic(chat_id);
        self.chat_topics.open(topic.clone()).await?;
        self.chats_store.join(&topic.0).await?;
        Ok(self.chat_handle(topic))
    }

    /// Stops syncing the chat. It stays with every other node that is in it.
    pub async fn leave_chat(&self, chat_id: ChatId) -> anyhow::Result<()> {
        let topic = ChatTopic(chat_id);
        self.chat_topics.close(&topic).await?;
        self.chats_store.leave(&topic.0).await
    }

    /// Fails if this node is not in the chat.
    pub async fn chat(self: &Arc<Self>, chat_id: ChatId) -> anyhow::Result<ChatHandle> {
        anyhow::ensure!(
            self.chats_store.is_joined(&chat_id).await?,
            "not in chat {chat_id}"
        );
        Ok(self.chat_handle(ChatTopic(chat_id)))
    }

    pub fn chats_events(&self) -> BroadcastStream<ChatsEvent> {
        self.chats_store.chats_events()
    }

    fn chat_handle(self: &Arc<Self>, topic: ChatTopic) -> ChatHandle {
        ChatHandle {
            node: self.clone(),
            topic,
        }
    }
}

/// Reads and writes the topic of one chat this node is in.
#[derive(Clone)]
pub struct ChatHandle {
    node: Arc<Node>,
    topic: ChatTopic,
}

impl ChatHandle {
    pub fn id(&self) -> &ChatId {
        &self.topic.0
    }

    pub async fn summary(&self) -> anyhow::Result<ChatSummary> {
        self.node.chats_store.summary(self.id()).await
    }

    pub async fn rename(&self, name: String) -> anyhow::Result<()> {
        self.publish(ChatOp::Rename { name }).await
    }

    /// Newest first: up to `limit` messages sent before `before`, or the
    /// newest ones without it.
    pub async fn messages(
        &self,
        before: Option<&MessageId>,
        limit: u32,
    ) -> anyhow::Result<Vec<Message>> {
        self.node
            .chats_store
            .messages(self.id(), before, limit)
            .await
    }

    /// `None` if there is no such message, or it was deleted.
    pub async fn message(&self, message_id: &MessageId) -> anyhow::Result<Option<Message>> {
        self.node.chats_store.message(self.id(), message_id).await
    }

    pub async fn create_message(&self, text: String) -> anyhow::Result<MessageId> {
        let message = MessageId(random_id());
        self.publish(ChatOp::CreateMessage {
            message: message.clone(),
            text,
        })
        .await?;
        Ok(message)
    }

    pub async fn edit_message(&self, message: MessageId, text: String) -> anyhow::Result<()> {
        self.publish(ChatOp::EditMessage { message, text }).await
    }

    pub async fn delete_message(&self, message: MessageId) -> anyhow::Result<()> {
        self.publish(ChatOp::DeleteMessage { message }).await
    }

    pub fn events(
        &self,
    ) -> impl Stream<Item = Result<ChatEvent, BroadcastStreamRecvError>> + Send + 'static + use<>
    {
        let id = self.id().clone();
        self.node.chats_store.message_events().filter(move |event| {
            let in_this_chat = match event {
                Ok(event) => event.chat_id() == &id,
                Err(BroadcastStreamRecvError::Lagged(_)) => true,
            };
            std::future::ready(in_this_chat)
        })
    }

    async fn publish(&self, op: ChatOp) -> anyhow::Result<()> {
        self.node.chat_topics.publish(&self.topic, op).await
    }
}
