//! Thin adapters from the webview to the node's domain handles. A write
//! returns what it wrote, read back from the node, so the frontend can show
//! it without waiting for the event that announces it.

use std::sync::Arc;

use anyhow::anyhow;
use chat_node::Node;
use chat_node::chats::{
    ChatHandle, ChatId, ChatSummary, Message, MessageId, MessageRefsPage, MessagesPage, SortKey,
};
use chat_node::profiles::Profile;
use tauri::State;

type CommandResult<T> = Result<T, String>;

fn stringify(err: anyhow::Error) -> String {
    format!("{err:#}")
}

/// A write is readable as soon as it returns, so this sees it.
async fn read_message(chat_handle: &ChatHandle, message_id: &MessageId) -> anyhow::Result<Message> {
    let message = chat_handle.message(message_id).await?;
    message.ok_or_else(|| anyhow!("no message {message_id:?}"))
}

#[tauri::command]
pub async fn my_profile(node: State<'_, Arc<Node>>) -> CommandResult<Option<Profile>> {
    node.profiles().my_profile().await.map_err(stringify)
}

#[tauri::command]
pub async fn set_my_profile(
    node: State<'_, Arc<Node>>,
    profile: Profile,
) -> CommandResult<Profile> {
    let profiles_handle = node.profiles();
    async {
        profiles_handle.set_my_profile(profile).await?;
        let profile = profiles_handle.my_profile().await?;
        profile.ok_or_else(|| anyhow!("the profile was set but cannot be read"))
    }
    .await
    .map_err(stringify)
}

#[tauri::command]
pub async fn chats(node: State<'_, Arc<Node>>) -> CommandResult<Vec<ChatSummary>> {
    node.chats().await.map_err(stringify)
}

#[tauri::command]
pub async fn create_chat(node: State<'_, Arc<Node>>, name: String) -> CommandResult<ChatSummary> {
    async { node.create_chat(name).await?.summary().await }
        .await
        .map_err(stringify)
}

/// The chat's name is empty until a peer that has it is found.
#[tauri::command]
pub async fn join_chat(node: State<'_, Arc<Node>>, chat_id: ChatId) -> CommandResult<ChatSummary> {
    async { node.join_chat(chat_id).await?.summary().await }
        .await
        .map_err(stringify)
}

/// Returns the id of the chat left.
#[tauri::command]
pub async fn leave_chat(node: State<'_, Arc<Node>>, chat_id: ChatId) -> CommandResult<ChatId> {
    let left = node.leave_chat(chat_id.clone()).await;
    left.map_err(stringify)?;
    Ok(chat_id)
}

#[tauri::command]
pub async fn rename_chat(
    node: State<'_, Arc<Node>>,
    chat_id: ChatId,
    name: String,
) -> CommandResult<ChatSummary> {
    async {
        let chat_handle = node.chat(chat_id).await?;
        chat_handle.rename(name).await?;
        chat_handle.summary().await
    }
    .await
    .map_err(stringify)
}

/// The messages with keys in `[from, to)`, newest first, and the range they
/// cover; `ChatHandle::messages` says what each combination reads.
#[tauri::command]
pub async fn messages(
    node: State<'_, Arc<Node>>,
    chat_id: ChatId,
    from: Option<SortKey>,
    to: Option<SortKey>,
    limit: Option<u32>,
) -> CommandResult<MessagesPage> {
    async {
        let chat_handle = node.chat(chat_id).await?;
        chat_handle.messages(from, to, limit).await
    }
    .await
    .map_err(stringify)
}

/// The same range as `messages`, with refs in place of the messages.
#[tauri::command]
pub async fn get_message_page(
    node: State<'_, Arc<Node>>,
    chat_id: ChatId,
    from: Option<SortKey>,
    to: Option<SortKey>,
    limit: Option<u32>,
) -> CommandResult<MessageRefsPage> {
    async {
        let chat_handle = node.chat(chat_id).await?;
        chat_handle.message_page(from, to, limit).await
    }
    .await
    .map_err(stringify)
}

/// The messages with these ids, in any chat this node is in; missing or
/// deleted ones are left out.
#[tauri::command]
pub async fn get_messages(
    node: State<'_, Arc<Node>>,
    message_ids: Vec<MessageId>,
) -> CommandResult<Vec<Message>> {
    node.messages(&message_ids).await.map_err(stringify)
}

/// One message as this node has it now, `None` if there is no such message
/// (or it was deleted).
#[tauri::command]
pub async fn message(
    node: State<'_, Arc<Node>>,
    chat_id: ChatId,
    message_id: MessageId,
) -> CommandResult<Option<Message>> {
    async { node.chat(chat_id).await?.message(&message_id).await }
        .await
        .map_err(stringify)
}

#[tauri::command]
pub async fn create_message(
    node: State<'_, Arc<Node>>,
    chat_id: ChatId,
    text: String,
) -> CommandResult<Message> {
    async {
        let chat_handle = node.chat(chat_id).await?;
        let message_id = chat_handle.create_message(text).await?;
        read_message(&chat_handle, &message_id).await
    }
    .await
    .map_err(stringify)
}

#[tauri::command]
pub async fn edit_message(
    node: State<'_, Arc<Node>>,
    chat_id: ChatId,
    message_id: MessageId,
    text: String,
) -> CommandResult<Message> {
    async {
        let chat_handle = node.chat(chat_id).await?;
        chat_handle.edit_message(message_id.clone(), text).await?;
        read_message(&chat_handle, &message_id).await
    }
    .await
    .map_err(stringify)
}

/// Returns the id of the message deleted.
#[tauri::command]
pub async fn delete_message(
    node: State<'_, Arc<Node>>,
    chat_id: ChatId,
    message_id: MessageId,
) -> CommandResult<MessageId> {
    async {
        let chat_handle = node.chat(chat_id).await?;
        chat_handle.delete_message(message_id.clone()).await?;
        Ok(message_id)
    }
    .await
    .map_err(stringify)
}
