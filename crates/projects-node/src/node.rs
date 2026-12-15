//! The node: p2panda, the database, and the topics that are open.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use futures::StreamExt;
use p2panda::node::AckPolicy;
use p2panda::streams::{StreamEvent, StreamPublisher, StreamSubscription};
use p2panda::{Credentials, NetworkId, VerifyingKey};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};
use tokio::sync::Mutex;
use tokio::task::AbortHandle;

use crate::profiles::apply::ProfilesReducer;
use crate::profiles::ops::ProfileOp;
use crate::projects::apply::ProjectReducer;
use crate::projects::ops::ProjectOp;
use crate::reducer::Reducer;
use crate::topic::{Op, Topic};

pub struct NodeConfig {
    pub data_dir: PathBuf,
    /// Nodes only find and sync with nodes on the same network.
    pub network: String,
}

pub(crate) struct Node {
    p2p: p2panda::Node,
    db: SqlitePool,
    me: VerifyingKey,
    // Every kind of topic this app has, and the ones of each that are open.
    profile_topics: OpenTopics<ProfileOp, ProfilesReducer>,
    project_topics: OpenTopics<ProjectOp, ProjectReducer>,
}

impl Holds<ProfileOp> for Node {
    type Reducer = ProfilesReducer;

    fn open_topics(&self) -> &OpenTopics<ProfileOp, ProfilesReducer> {
        &self.profile_topics
    }
}

impl Holds<ProjectOp> for Node {
    type Reducer = ProjectReducer;

    fn open_topics(&self) -> &OpenTopics<ProjectOp, ProjectReducer> {
        &self.project_topics
    }
}

/// The node has topics carrying `O`, applied by `Reducer`.
pub(crate) trait Holds<O: Op> {
    type Reducer: Reducer<O>;

    fn open_topics(&self) -> &OpenTopics<O, Self::Reducer>;
}

pub(crate) type OpenTopics<O, R> = Mutex<HashMap<p2panda::Topic, OpenTopic<O, R>>>;

pub(crate) struct OpenTopic<O, R> {
    publisher: StreamPublisher<O>,
    reducer: Arc<R>,
    /// Held while one operation of this topic is applied, by the task that
    /// reads the topic and by `publish`, so they never interleave.
    apply_lock: Arc<Mutex<()>>,
    task: AbortHandle,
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
        let db = open_database(&data_dir.join("projection.sqlite")).await?;

        Ok(Arc::new(Self {
            p2p,
            db,
            me,
            profile_topics: Mutex::default(),
            project_topics: Mutex::default(),
        }))
    }

    pub fn me(&self) -> VerifyingKey {
        self.me
    }

    /// Where features keep what they have applied.
    pub fn db(&self) -> &SqlitePool {
        &self.db
    }

    /// Starts syncing `topic` and applying the operations that arrive on it
    /// with `reducer`. Does nothing if the topic is already open.
    pub async fn open_topic<O: Op>(
        &self,
        topic: Topic<O>,
        reducer: <Self as Holds<O>>::Reducer,
    ) -> anyhow::Result<()>
    where
        Self: Holds<O>,
    {
        let mut open_topics = Holds::<O>::open_topics(self).lock().await;
        if open_topics.contains_key(&topic.id()) {
            return Ok(());
        }
        let (publisher, operations) = self.p2p.stream::<O>(topic.id()).await?;
        let reducer = Arc::new(reducer);
        let apply_lock = Arc::<Mutex<()>>::default();
        let task = tokio::spawn(apply_operations(
            operations,
            reducer.clone(),
            apply_lock.clone(),
        ));
        open_topics.insert(
            topic.id(),
            OpenTopic {
                publisher,
                reducer,
                apply_lock,
                task: task.abort_handle(),
            },
        );
        Ok(())
    }

    /// Publishes `op` and applies it, so a read right after this returns
    /// sees the write. Fails if the topic is not open.
    pub async fn publish<O: Op>(&self, topic: Topic<O>, op: O) -> anyhow::Result<()>
    where
        Self: Holds<O>,
    {
        let (publisher, reducer, apply_lock) = {
            let open_topics = Holds::<O>::open_topics(self).lock().await;
            let open_topic = open_topics
                .get(&topic.id())
                .ok_or_else(|| anyhow::anyhow!("{topic:?} is not open"))?;
            (
                open_topic.publisher.clone(),
                open_topic.reducer.clone(),
                open_topic.apply_lock.clone(),
            )
        };
        let published = publisher.publish(op.clone()).await?.await?;
        let _applying = apply_lock.lock().await;
        reducer.apply(published.header(), &op).await
    }

    /// Stops syncing and applying `topic`.
    pub async fn close_topic<O: Op>(&self, topic: Topic<O>) -> anyhow::Result<()>
    where
        Self: Holds<O>,
    {
        let closed = Holds::<O>::open_topics(self)
            .lock()
            .await
            .remove(&topic.id());
        if let Some(open_topic) = closed {
            open_topic.task.abort();
            open_topic.publisher.close().await?;
        }
        Ok(())
    }
}

/// Applies every operation that arrives on a topic, whoever wrote it, and
/// acks it so p2panda does not replay it at the next start.
async fn apply_operations<O: Op>(
    mut operations: StreamSubscription<O>,
    reducer: Arc<impl Reducer<O>>,
    apply_lock: Arc<Mutex<()>>,
) {
    while let Some(event) = operations.next().await {
        let StreamEvent::Processed { operation, .. } = event else {
            continue;
        };
        let _applying = apply_lock.lock().await;
        let header = operation.processed().header();
        match reducer.apply(header, operation.message()).await {
            Ok(()) => {
                if let Err(err) = operations.ack(operation.id()).await {
                    tracing::error!(%err, "failed to ack operation");
                }
            }
            // Left unacked so it is replayed on the next start.
            Err(err) => tracing::error!(%err, "failed to apply operation"),
        }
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
