//! The node: every feature's table, events and open topics.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use p2panda::node::AckPolicy;
use p2panda::{Credentials, NetworkId, VerifyingKey};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};
use tokio::sync::Mutex;

use crate::chats::store::ChatsStore;
use crate::chats::topic::ChatTopic;
use crate::open_topics::OpenTopics;
use crate::profiles::store::ProfilesStore;
use crate::profiles::topic::ProfileTopic;

pub struct NodeConfig {
    pub data_dir: PathBuf,
    /// Nodes only find and sync with nodes on the same network.
    pub network: String,
}

pub struct Node {
    me: VerifyingKey,
    pub(crate) profiles_store: ProfilesStore,
    pub(crate) profile_topics: OpenTopics<ProfileTopic>,
    pub(crate) chats_store: ChatsStore,
    pub(crate) chat_topics: OpenTopics<ChatTopic>,
}

impl Node {
    pub async fn spawn(config: NodeConfig) -> anyhow::Result<Arc<Self>> {
        let data_dir = config.data_dir;
        tokio::fs::create_dir_all(&data_dir).await?;
        let credentials = load_or_create_credentials(&data_dir.join("credentials.json")).await?;
        let me = credentials.verifying_key();
        let database_url = format!(
            "sqlite://{}?mode=rwc",
            data_dir.join("p2panda.sqlite").display()
        );

        let p2p = p2panda::builder()
            .credentials(credentials)
            .database_url(&database_url)
            .network_id(network_id(&config.network))
            // An operation is acked once its reducer has applied it.
            .ack_policy(AckPolicy::Explicit)
            .spawn()
            .await?;
        let p2p = Arc::new(p2p);
        let db = open_database(&data_dir.join("projection.sqlite")).await?;

        let profiles_store = ProfilesStore::create(&db).await?;
        let chats_store = ChatsStore::create(&db).await?;
        let apply_lock = Arc::<Mutex<()>>::default();
        let node = Arc::new(Self {
            me,
            profile_topics: OpenTopics::new(
                p2p.clone(),
                profiles_store.clone(),
                apply_lock.clone(),
            ),
            profiles_store,
            chat_topics: OpenTopics::new(p2p, chats_store.clone(), apply_lock),
            chats_store,
        });
        node.open_my_profile().await?;
        node.reopen_joined_chats().await?;
        Ok(node)
    }

    pub fn me(&self) -> VerifyingKey {
        self.me
    }
}

async fn open_database(path: &Path) -> anyhow::Result<SqlitePool> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    Ok(SqlitePool::connect_with(options).await?)
}

fn network_id(network: &str) -> NetworkId {
    p2panda::Hash::digest(network.as_bytes()).into()
}

async fn load_or_create_credentials(path: &Path) -> anyhow::Result<Credentials> {
    if let Ok(json) = tokio::fs::read(path).await {
        return Ok(serde_json::from_slice(&json)?);
    }
    let credentials = Credentials::generate();
    tokio::fs::write(path, serde_json::to_vec(&credentials)?).await?;
    Ok(credentials)
}
