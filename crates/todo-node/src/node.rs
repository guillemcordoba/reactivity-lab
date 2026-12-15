use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use futures::StreamExt;
use p2panda::node::AckPolicy;
use p2panda::streams::{StreamEvent, StreamPublisher, StreamSubscription};
use p2panda::{Credentials, NetworkId, VerifyingKey};
use tokio::sync::broadcast;

use crate::events::{ProfileEvent, TodoListEvent};
use crate::ops::{ProfileOp, TodoListOp};
use crate::profiles::Profiles;
use crate::projection::{OpVersion, Projection};
use crate::todo_list::TodoList;
use crate::topic::{Topic, TopicKind, kind};

const EVENTS_CAPACITY: usize = 1024;

pub struct NodeConfig {
    pub data_dir: PathBuf,
    /// Nodes only find and sync with nodes on the same network.
    pub network: String,
}

/// A p2panda node that speaks profiles and todos. Its topics, operations and
/// projection stay inside: callers go through [`TodoNode::profiles`] and
/// [`TodoNode::todo_list`].
#[derive(Clone)]
pub struct TodoNode {
    inner: Arc<Inner>,
}

struct Inner {
    // Dropping the node stops networking and sync.
    _p2p: p2panda::Node,
    me: VerifyingKey,
    projection: Projection,
    my_profile: OpenTopic<kind::Profile, ProfileEvent>,
    todo_list: OpenTopic<kind::TodoList, TodoListEvent>,
}

/// A topic being synced and projected: where to publish its operations, and
/// where the changes they make are announced.
pub(crate) struct OpenTopic<K: TopicKind, Event> {
    publisher: StreamPublisher<K::Op>,
    pub events: broadcast::Sender<Event>,
}

impl<K: TopicKind, Event: Clone> OpenTopic<K, Event> {
    async fn open(
        p2p: &p2panda::Node,
        topic: Topic<K>,
    ) -> anyhow::Result<(Self, StreamSubscription<K::Op>)> {
        let (publisher, subscription) = p2p.stream::<K::Op>(topic.untyped()).await?;
        let open_topic = Self {
            publisher,
            events: broadcast::channel(EVENTS_CAPACITY).0,
        };
        Ok((open_topic, subscription))
    }

    pub async fn publish(&self, op: K::Op) -> anyhow::Result<()> {
        self.publisher.publish(op).await?.await?;
        Ok(())
    }
}

/// How the operations of topic kind `K` land in the projection and get announced.
trait Project<K: TopicKind> {
    fn project(
        &self,
        op: &K::Op,
        version: OpVersion,
    ) -> impl Future<Output = anyhow::Result<()>> + Send;
}

impl TodoNode {
    pub async fn spawn(config: NodeConfig) -> anyhow::Result<Self> {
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
            .ack_policy(AckPolicy::Explicit)
            .spawn()
            .await?;
        let projection = Projection::open(&data_dir.join("projection.sqlite")).await?;

        let (my_profile, my_profile_ops) =
            OpenTopic::open(&p2p, Topic::<kind::Profile>::of(me)).await?;
        let (todo_list, todo_list_ops) =
            OpenTopic::open(&p2p, Topic::<kind::TodoList>::shared()).await?;
        let node = Self {
            inner: Arc::new(Inner {
                _p2p: p2p,
                me,
                projection,
                my_profile,
                todo_list,
            }),
        };
        tokio::spawn(node.clone().process::<kind::Profile>(my_profile_ops));
        tokio::spawn(node.clone().process::<kind::TodoList>(todo_list_ops));
        Ok(node)
    }

    pub fn profiles(&self) -> Profiles {
        Profiles::new(self.clone())
    }

    pub fn todo_list(&self) -> TodoList {
        TodoList::new(self.clone())
    }

    pub(crate) fn me(&self) -> VerifyingKey {
        self.inner.me
    }

    pub(crate) fn projection(&self) -> &Projection {
        &self.inner.projection
    }

    pub(crate) fn my_profile_topic(&self) -> &OpenTopic<kind::Profile, ProfileEvent> {
        &self.inner.my_profile
    }

    pub(crate) fn todo_list_topic(&self) -> &OpenTopic<kind::TodoList, TodoListEvent> {
        &self.inner.todo_list
    }

    async fn process<K: TopicKind>(self, mut subscription: StreamSubscription<K::Op>)
    where
        Self: Project<K>,
    {
        let kind = std::any::type_name::<K>();
        while let Some(event) = subscription.next().await {
            let StreamEvent::Processed { operation, .. } = event else {
                continue;
            };
            let version = OpVersion::new(operation.timestamp(), operation.id());
            match self.project(operation.message(), version).await {
                Ok(()) => {
                    if let Err(err) = subscription.ack(operation.id()).await {
                        tracing::error!(kind, %err, "failed to ack operation");
                    }
                }
                // Left unacked so it is replayed on the next start.
                Err(err) => tracing::error!(kind, %err, "failed to project operation"),
            }
        }
    }
}

impl Project<kind::Profile> for TodoNode {
    async fn project(&self, op: &ProfileOp, version: OpVersion) -> anyhow::Result<()> {
        let event = self
            .inner
            .projection
            .apply_profile_op(self.inner.me, op, version)
            .await?;
        if let Some(event) = event {
            let _no_subscribers = self.inner.my_profile.events.send(event);
        }
        Ok(())
    }
}

impl Project<kind::TodoList> for TodoNode {
    async fn project(&self, op: &TodoListOp, version: OpVersion) -> anyhow::Result<()> {
        let event = self
            .inner
            .projection
            .apply_todo_list_op(op, version)
            .await?;
        if let Some(event) = event {
            let _no_subscribers = self.inner.todo_list.events.send(event);
        }
        Ok(())
    }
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
