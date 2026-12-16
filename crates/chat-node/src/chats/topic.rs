use p2panda::operation::Header;
use serde::{Deserialize, Serialize};

use super::store::ChatsStore;
use super::{ChatId, MessageId};
use crate::topic::{Topic, derive_topic_id};

/// The topic of one chat: its name and its messages.
#[derive(Clone, Debug)]
pub(crate) struct ChatTopic(pub(super) ChatId);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) enum ChatOp {
    Rename { name: String },
    CreateMessage { message: MessageId, text: String },
    EditMessage { message: MessageId, text: String },
    DeleteMessage { message: MessageId },
}

impl Topic for ChatTopic {
    type Op = ChatOp;
    type Store = ChatsStore;

    fn id(&self) -> p2panda::Topic {
        derive_topic_id(&[b"chat:", self.0.0.as_bytes()])
    }

    async fn apply(&self, store: &ChatsStore, header: &Header, op: &ChatOp) -> anyhow::Result<()> {
        let Self(chat_id) = self;
        let written = sort_key(header);
        match op {
            ChatOp::Rename { name } => store.rename(chat_id, name, &written).await,
            ChatOp::CreateMessage { message, text } => {
                store.create_message(chat_id, message, text, &written).await
            }
            ChatOp::EditMessage { message, text } => {
                store.edit_message(chat_id, message, text, &written).await
            }
            ChatOp::DeleteMessage { message } => {
                store.delete_message(chat_id, message, &written).await
            }
        }
    }
}

/// Sorts writes the same way on every node: by the operation's timestamp, its
/// hash breaking ties. It orders messages, and of two concurrent writes to a
/// chat's name or a message's text, the later one wins.
fn sort_key(header: &Header) -> String {
    let timestamp: u64 = header.extensions.timestamp().into();
    format!("{timestamp:020}-{}", header.hash())
}
