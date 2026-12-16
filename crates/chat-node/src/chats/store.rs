use sqlx::SqlitePool;
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;

use super::{ChatEvent, ChatId, ChatSummary, ChatsEvent, Message, MessageId};

const EVENTS_KEPT_FOR_A_SLOW_SUBSCRIBER: usize = 1024;

/// The chats and messages this node has applied. A write that changes
/// something announces it.
///
/// `joined` is local to this node and never synced. Deleted messages stay as
/// tombstones, so a late `EditMessage` cannot bring them back, and a page
/// anchored to a deleted message still knows where it starts.
#[derive(Clone)]
pub(crate) struct ChatsStore {
    pool: SqlitePool,
    chats_events: broadcast::Sender<ChatsEvent>,
    /// Every chat's message events: a subscriber picks out its chat's.
    message_events: broadcast::Sender<ChatEvent>,
}

/// A chat and its last message, flattened by the `LEFT JOIN` that reads them.
#[derive(sqlx::FromRow)]
struct ChatRow {
    id: String,
    name: String,
    message_id: Option<String>,
    message_text: Option<String>,
    message_sort_key: Option<String>,
}

impl From<ChatRow> for ChatSummary {
    fn from(row: ChatRow) -> Self {
        let id = ChatId(row.id);
        let last_message = match (row.message_id, row.message_text, row.message_sort_key) {
            (Some(message_id), Some(text), Some(sort_key)) => Some(Message {
                id: MessageId(message_id),
                chat_id: id.clone(),
                text,
                sort_key,
            }),
            _ => None,
        };
        Self {
            id,
            name: row.name,
            last_message,
        }
    }
}

// Macros rather than consts: sqlx only takes SQL it can see is static, and
// `concat!` only joins literals.
macro_rules! select_chats {
    () => {
        "SELECT chats.id, chats.name, messages.id AS message_id,
        messages.text AS message_text, messages.created_version AS message_sort_key
    FROM chats LEFT JOIN messages ON messages.rowid = (
        SELECT rowid FROM messages WHERE chat_id = chats.id AND deleted = 0
        ORDER BY created_version DESC LIMIT 1
    )"
    };
}

macro_rules! select_messages {
    () => {
        "SELECT id, chat_id, text, created_version AS sort_key FROM messages"
    };
}

impl ChatsStore {
    pub(crate) async fn create(pool: &SqlitePool) -> anyhow::Result<Self> {
        sqlx::raw_sql(
            "CREATE TABLE IF NOT EXISTS chats (
                id TEXT PRIMARY KEY,
                joined INTEGER NOT NULL DEFAULT 0,
                name TEXT NOT NULL DEFAULT '',
                name_version TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS messages (
                chat_id TEXT NOT NULL,
                id TEXT NOT NULL,
                text TEXT NOT NULL,
                created_version TEXT NOT NULL,
                version TEXT NOT NULL,
                deleted INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (chat_id, id)
            );
            CREATE INDEX IF NOT EXISTS messages_in_order ON messages (chat_id, created_version)",
        )
        .execute(pool)
        .await?;
        Ok(Self {
            pool: pool.clone(),
            chats_events: broadcast::channel(EVENTS_KEPT_FOR_A_SLOW_SUBSCRIBER).0,
            message_events: broadcast::channel(EVENTS_KEPT_FOR_A_SLOW_SUBSCRIBER).0,
        })
    }

    pub(super) fn chats_events(&self) -> BroadcastStream<ChatsEvent> {
        BroadcastStream::new(self.chats_events.subscribe())
    }

    pub(super) fn message_events(&self) -> BroadcastStream<ChatEvent> {
        BroadcastStream::new(self.message_events.subscribe())
    }

    async fn announce_chat(&self, chat_id: &ChatId) -> anyhow::Result<()> {
        let chat = self.summary(chat_id).await?;
        let _no_subscribers = self.chats_events.send(ChatsEvent::ChatUpserted { chat });
        Ok(())
    }

    /// Announces the message as it is stored, which is not always what the
    /// operation said: an edit can arrive before the post it follows. A
    /// message is posted the first time this node has it, by whichever
    /// operation brings it, and edited every time after. Its chat is announced
    /// too, since its last message may have changed.
    async fn announce_message(
        &self,
        chat_id: &ChatId,
        message_id: &MessageId,
        first_seen: bool,
    ) -> anyhow::Result<()> {
        if let Some(message) = self.message(chat_id, message_id).await? {
            let event = if first_seen {
                ChatEvent::MessagePosted { message }
            } else {
                ChatEvent::MessageEdited { message }
            };
            let _no_subscribers = self.message_events.send(event);
        }
        self.announce_chat(chat_id).await
    }

    pub(super) async fn joined(&self) -> anyhow::Result<Vec<ChatSummary>> {
        let rows: Vec<ChatRow> = sqlx::query_as(concat!(
            select_chats!(),
            " WHERE chats.joined = 1 ORDER BY chats.rowid"
        ))
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(ChatSummary::from).collect())
    }

    pub(super) async fn summary(&self, chat_id: &ChatId) -> anyhow::Result<ChatSummary> {
        let row: ChatRow = sqlx::query_as(concat!(select_chats!(), " WHERE chats.id = ?"))
            .bind(&chat_id.0)
            .fetch_one(&self.pool)
            .await?;
        Ok(row.into())
    }

    pub(super) async fn join(&self, chat_id: &ChatId) -> anyhow::Result<()> {
        let written = sqlx::query(
            "INSERT INTO chats (id, joined) VALUES (?1, 1)
             ON CONFLICT (id) DO UPDATE SET joined = 1 WHERE chats.joined = 0",
        )
        .bind(&chat_id.0)
        .execute(&self.pool)
        .await?
        .rows_affected();
        if written > 0 {
            self.announce_chat(chat_id).await?;
        }
        Ok(())
    }

    pub(super) async fn is_joined(&self, chat_id: &ChatId) -> anyhow::Result<bool> {
        let joined: Option<(i64,)> =
            sqlx::query_as("SELECT 1 FROM chats WHERE id = ? AND joined = 1")
                .bind(&chat_id.0)
                .fetch_optional(&self.pool)
                .await?;
        Ok(joined.is_some())
    }

    pub(super) async fn leave(&self, chat_id: &ChatId) -> anyhow::Result<()> {
        let written = sqlx::query("UPDATE chats SET joined = 0 WHERE id = ? AND joined = 1")
            .bind(&chat_id.0)
            .execute(&self.pool)
            .await?
            .rows_affected();
        if written > 0 {
            let _no_subscribers = self.chats_events.send(ChatsEvent::ChatRemoved {
                chat_id: chat_id.clone(),
            });
        }
        Ok(())
    }

    /// Last writer wins.
    pub(super) async fn rename(
        &self,
        chat_id: &ChatId,
        name: &str,
        written: &str,
    ) -> anyhow::Result<()> {
        let written = sqlx::query(
            "INSERT INTO chats (id, name, name_version) VALUES (?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET name = ?2, name_version = ?3
             WHERE ?3 > chats.name_version",
        )
        .bind(&chat_id.0)
        .bind(name)
        .bind(written)
        .execute(&self.pool)
        .await?
        .rows_affected();
        if written > 0 {
            self.announce_chat(chat_id).await?;
        }
        Ok(())
    }

    /// Newest first: up to `limit` messages sent before `before`, or the
    /// newest ones without it. Anchored to a message rather than an offset, so
    /// a page stays the same when messages arrive or are deleted after it.
    /// A cursor this node has never seen gives no messages.
    pub(super) async fn messages(
        &self,
        chat_id: &ChatId,
        before: Option<&MessageId>,
        limit: u32,
    ) -> anyhow::Result<Vec<Message>> {
        let messages = sqlx::query_as(concat!(
            select_messages!(),
            "
             WHERE chat_id = ?1 AND deleted = 0 AND (?2 IS NULL OR created_version < (
                 SELECT created_version FROM messages WHERE chat_id = ?1 AND id = ?2
             ))
             ORDER BY created_version DESC LIMIT ?3"
        ))
        .bind(&chat_id.0)
        .bind(before.map(|message| &message.0))
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(messages)
    }

    /// `None` if the message is not there or was deleted.
    pub(super) async fn message(
        &self,
        chat_id: &ChatId,
        message_id: &MessageId,
    ) -> anyhow::Result<Option<Message>> {
        let message = sqlx::query_as(concat!(
            select_messages!(),
            " WHERE chat_id = ? AND id = ? AND deleted = 0"
        ))
        .bind(&chat_id.0)
        .bind(&message_id.0)
        .fetch_optional(&self.pool)
        .await?;
        Ok(message)
    }

    /// Whether this node has had the message, even if it was deleted since.
    /// Operations on one chat are applied one at a time, so this holds until
    /// the write that follows it.
    async fn has_had(&self, chat_id: &ChatId, message_id: &MessageId) -> anyhow::Result<bool> {
        let row: Option<(i64,)> =
            sqlx::query_as("SELECT 1 FROM messages WHERE chat_id = ? AND id = ?")
                .bind(&chat_id.0)
                .bind(&message_id.0)
                .fetch_optional(&self.pool)
                .await?;
        Ok(row.is_some())
    }

    /// If an edit got here first, the message keeps the edit's text and moves
    /// to when it was posted.
    pub(super) async fn post_message(
        &self,
        chat_id: &ChatId,
        message_id: &MessageId,
        text: &str,
        written: &str,
    ) -> anyhow::Result<()> {
        let first_seen = !self.has_had(chat_id, message_id).await?;
        let changed = sqlx::query(
            "INSERT INTO messages (chat_id, id, text, created_version, version) VALUES (?1, ?2, ?3, ?4, ?4)
             ON CONFLICT (chat_id, id) DO UPDATE SET created_version = ?4
             WHERE messages.deleted = 0 AND ?4 < messages.created_version",
        )
        .bind(&chat_id.0)
        .bind(&message_id.0)
        .bind(text)
        .bind(written)
        .execute(&self.pool)
        .await?
        .rows_affected();
        if changed > 0 {
            self.announce_message(chat_id, message_id, first_seen)
                .await?;
        }
        Ok(())
    }

    /// Last writer wins. An edit that gets here before its message's post is
    /// kept, not dropped.
    pub(super) async fn edit_message(
        &self,
        chat_id: &ChatId,
        message_id: &MessageId,
        text: &str,
        written: &str,
    ) -> anyhow::Result<()> {
        let first_seen = !self.has_had(chat_id, message_id).await?;
        let changed = sqlx::query(
            "INSERT INTO messages (chat_id, id, text, created_version, version) VALUES (?1, ?2, ?3, ?4, ?4)
             ON CONFLICT (chat_id, id) DO UPDATE SET text = ?3, version = ?4
             WHERE messages.deleted = 0 AND ?4 > messages.version",
        )
        .bind(&chat_id.0)
        .bind(&message_id.0)
        .bind(text)
        .bind(written)
        .execute(&self.pool)
        .await?
        .rows_affected();
        if changed > 0 {
            self.announce_message(chat_id, message_id, first_seen)
                .await?;
        }
        Ok(())
    }

    /// A delete always wins.
    pub(super) async fn delete_message(
        &self,
        chat_id: &ChatId,
        message_id: &MessageId,
        written: &str,
    ) -> anyhow::Result<()> {
        let changed = sqlx::query(
            "INSERT INTO messages (chat_id, id, text, created_version, version, deleted) VALUES (?1, ?2, '', ?3, ?3, 1)
             ON CONFLICT (chat_id, id) DO UPDATE SET text = '', deleted = 1
             WHERE messages.deleted = 0",
        )
        .bind(&chat_id.0)
        .bind(&message_id.0)
        .bind(written)
        .execute(&self.pool)
        .await?
        .rows_affected();
        if changed > 0 {
            let _no_subscribers = self.message_events.send(ChatEvent::MessageDeleted {
                chat_id: chat_id.clone(),
                message_id: message_id.clone(),
            });
            self.announce_chat(chat_id).await?;
        }
        Ok(())
    }
}
