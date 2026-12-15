//! The one generic piece: opening a typed topic and feeding its operations to
//! the reducer of the feature that owns it. It knows nothing about the domain.
//!
//! Every open topic is applied by one loop, one operation at a time, so there
//! is a single order of operations across all topics.

use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;

use futures::future::BoxFuture;
use futures::stream::{self, BoxStream};
use futures::{FutureExt, StreamExt};
use p2panda::Hash;
use p2panda::streams::{ProcessedOperation, StreamEvent, StreamPublisher, StreamSubscription};
use tokio::sync::{Mutex, mpsc, oneshot};
use tokio_stream::StreamMap;

use crate::topic::{Op, Topic};

/// Orders concurrent writes: timestamp first, operation hash to break ties.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OpVersion(String);

impl OpVersion {
    fn of<M>(operation: &ProcessedOperation<M>) -> Self {
        Self(format!("{:020}-{}", operation.timestamp(), operation.id()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// How a feature applies the operations of its topic, whoever wrote
/// them: this node or a peer.
pub trait Reducer<O: Op>: Send + Sync + 'static {
    fn apply(
        &self,
        topic: Topic<O>,
        op: &O,
        version: OpVersion,
    ) -> impl Future<Output = anyhow::Result<()>> + Send;
}

type Applied = Result<(), String>;
type Waiters = Arc<Mutex<HashMap<Hash, oneshot::Sender<Applied>>>>;

/// One operation ready to be applied, with its topic's types erased so the
/// loop can hold the operations of every kind.
type Application = BoxFuture<'static, ()>;

enum TopicChange {
    Opened {
        id: p2panda::Topic,
        applications: BoxStream<'static, Application>,
    },
    Closed {
        id: p2panda::Topic,
    },
}

#[derive(Clone)]
pub struct Topics {
    p2p: Arc<p2panda::Node>,
    changes: mpsc::UnboundedSender<TopicChange>,
}

impl Topics {
    pub fn new(p2p: p2panda::Node) -> Self {
        let (changes, topic_changes) = mpsc::unbounded_channel();
        tokio::spawn(apply_all_operations(topic_changes));
        Self {
            p2p: Arc::new(p2p),
            changes,
        }
    }

    /// Starts syncing `topic` and applying its operations with `reducer`, in
    /// the loop all topics share.
    pub async fn open<O: Op>(
        &self,
        topic: Topic<O>,
        reducer: impl Reducer<O>,
    ) -> anyhow::Result<OpenTopic<O>> {
        let (publisher, subscription) = self.p2p.stream::<O>(topic.untyped()).await?;
        let waiters = Waiters::default();
        let applying = Arc::new(ApplyingTopic {
            topic,
            subscription: Mutex::new(subscription),
            reducer,
            waiters: waiters.clone(),
        });
        self.change(TopicChange::Opened {
            id: topic.untyped(),
            applications: applying.applications(),
        })?;
        Ok(OpenTopic {
            id: topic.untyped(),
            publisher,
            waiters,
            topics: self.clone(),
        })
    }

    fn change(&self, change: TopicChange) -> anyhow::Result<()> {
        self.changes
            .send(change)
            .map_err(|_| anyhow::anyhow!("the loop applying operations has stopped"))
    }
}

async fn apply_all_operations(mut topic_changes: mpsc::UnboundedReceiver<TopicChange>) {
    let mut topics = StreamMap::new();
    loop {
        tokio::select! {
            change = topic_changes.recv() => match change {
                Some(TopicChange::Opened { id, applications }) => {
                    topics.insert(id, applications);
                }
                Some(TopicChange::Closed { id }) => {
                    topics.remove(&id);
                }
                None => return,
            },
            Some((_, application)) = topics.next(), if !topics.is_empty() => application.await,
        }
    }
}

struct ApplyingTopic<O: Op, R> {
    topic: Topic<O>,
    // The loop takes the next operation and acks the previous one at
    // different moments, never at once.
    subscription: Mutex<StreamSubscription<O>>,
    reducer: R,
    waiters: Waiters,
}

impl<O: Op, R: Reducer<O>> ApplyingTopic<O, R> {
    fn applications(self: Arc<Self>) -> BoxStream<'static, Application> {
        stream::unfold(self, |applying| async move {
            let operation = applying.next_operation().await?;
            let application = applying.clone().apply(operation).boxed();
            Some((application, applying))
        })
        .boxed()
    }

    async fn next_operation(&self) -> Option<ProcessedOperation<O>> {
        let mut subscription = self.subscription.lock().await;
        loop {
            if let StreamEvent::Processed { operation, .. } = subscription.next().await? {
                return Some(operation);
            }
        }
    }

    async fn apply(self: Arc<Self>, operation: ProcessedOperation<O>) {
        let topic = self.topic;
        let version = OpVersion::of(&operation);
        let applied = self
            .reducer
            .apply(topic, operation.message(), version)
            .await;
        match &applied {
            Ok(()) => {
                let acked = self.subscription.lock().await.ack(operation.id()).await;
                if let Err(err) = acked {
                    tracing::error!(?topic, %err, "failed to ack operation");
                }
            }
            // Left unacked so it is replayed on the next start.
            Err(err) => tracing::error!(?topic, %err, "failed to apply operation"),
        }
        if let Some(waiter) = self.waiters.lock().await.remove(&operation.id()) {
            let _publisher_gone = waiter.send(applied.map_err(|err| format!("{err:#}")));
        }
    }
}

/// A topic that is being synced and applied. Having one is the only way to
/// publish, so nothing can publish to a topic that is not open.
pub struct OpenTopic<O: Op> {
    id: p2panda::Topic,
    publisher: StreamPublisher<O>,
    waiters: Waiters,
    // Dropping the last `Topics` stops the loop and the p2panda node.
    topics: Topics,
}

impl<O: Op> Clone for OpenTopic<O> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            publisher: self.publisher.clone(),
            waiters: self.waiters.clone(),
            topics: self.topics.clone(),
        }
    }
}

impl<O: Op> OpenTopic<O> {
    /// Resolves once this node's reducer has applied the operation, so a read
    /// right after it sees the write.
    pub async fn publish(&self, op: O) -> anyhow::Result<()> {
        let (applied_tx, applied_rx) = oneshot::channel();
        let published = {
            // Held while publishing so the operation cannot be applied before
            // its waiter is registered.
            let mut waiters = self.waiters.lock().await;
            let published = self.publisher.publish(op).await?;
            waiters.insert(published.hash(), applied_tx);
            published
        };
        published.await?;
        applied_rx.await?.map_err(anyhow::Error::msg)
    }

    /// Stops syncing and applying the topic, for every clone of this handle.
    /// Publishes still waiting to be applied fail.
    pub async fn close(&self) -> anyhow::Result<()> {
        self.topics.change(TopicChange::Closed { id: self.id })?;
        self.waiters.lock().await.clear();
        self.publisher.close().await?;
        Ok(())
    }
}
