//! The one generic piece: opening a typed topic and feeding its operations to
//! the reducer of the feature that owns it. It knows nothing about the domain.

use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;

use futures::StreamExt;
use p2panda::Hash;
use p2panda::streams::{ProcessedOperation, StreamEvent, StreamPublisher, StreamSubscription};
use tokio::sync::{Mutex, oneshot};
use tokio::task::AbortHandle;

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

#[derive(Clone)]
pub struct Topics {
    p2p: Arc<p2panda::Node>,
}

impl Topics {
    pub fn new(p2p: p2panda::Node) -> Self {
        Self { p2p: Arc::new(p2p) }
    }

    /// Starts syncing `topic` and applying its operations with `reducer`, in
    /// a task of its own.
    pub async fn open<O: Op>(
        &self,
        topic: Topic<O>,
        reducer: impl Reducer<O>,
    ) -> anyhow::Result<OpenTopic<O>> {
        let (publisher, subscription) = self.p2p.stream::<O>(topic.untyped()).await?;
        let waiters = Waiters::default();
        let applying = tokio::spawn(apply_operations(
            topic,
            subscription,
            reducer,
            waiters.clone(),
        ))
        .abort_handle();
        Ok(OpenTopic {
            publisher,
            waiters,
            applying,
            _topics: self.clone(),
        })
    }
}

async fn apply_operations<O: Op>(
    topic: Topic<O>,
    mut subscription: StreamSubscription<O>,
    reducer: impl Reducer<O>,
    waiters: Waiters,
) {
    while let Some(event) = subscription.next().await {
        let StreamEvent::Processed { operation, .. } = event else {
            continue;
        };
        let version = OpVersion::of(&operation);
        let applied = reducer.apply(topic, operation.message(), version).await;
        match &applied {
            Ok(()) => {
                if let Err(err) = subscription.ack(operation.id()).await {
                    tracing::error!(?topic, %err, "failed to ack operation");
                }
            }
            // Left unacked so it is replayed on the next start.
            Err(err) => tracing::error!(?topic, %err, "failed to apply operation"),
        }
        if let Some(waiter) = waiters.lock().await.remove(&operation.id()) {
            let _publisher_gone = waiter.send(applied.map_err(|err| format!("{err:#}")));
        }
    }
}

/// A topic that is being synced and applied. Having one is the only way to
/// publish, so nothing can publish to a topic that is not open.
pub struct OpenTopic<O: Op> {
    publisher: StreamPublisher<O>,
    waiters: Waiters,
    applying: AbortHandle,
    // Dropping the last `Topics` stops the p2panda node.
    _topics: Topics,
}

impl<O: Op> Clone for OpenTopic<O> {
    fn clone(&self) -> Self {
        Self {
            publisher: self.publisher.clone(),
            waiters: self.waiters.clone(),
            applying: self.applying.clone(),
            _topics: self._topics.clone(),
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
        self.applying.abort();
        self.waiters.lock().await.clear();
        self.publisher.close().await?;
        Ok(())
    }
}
