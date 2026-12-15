//! The topics of one kind that are open: syncing them, applying what arrives
//! on them, and publishing to them.

use std::collections::HashMap;
use std::sync::Arc;

use futures::StreamExt;
use p2panda::streams::{StreamEvent, StreamPublisher, StreamSubscription};
use tokio::sync::Mutex;
use tokio::task::AbortHandle;

use crate::topic::Topic;

pub(crate) struct OpenTopics<T: Topic> {
    p2p: Arc<p2panda::Node>,
    store: T::Store,
    open: Mutex<HashMap<p2panda::Topic, OpenTopic<T>>>,
}

struct OpenTopic<T: Topic> {
    publisher: StreamPublisher<T::Op>,
    /// Held while one operation of this topic is applied, by the task that
    /// reads the topic and by `publish`, so they never interleave.
    apply_lock: Arc<Mutex<()>>,
    task: AbortHandle,
}

impl<T: Topic> OpenTopics<T> {
    pub(crate) fn new(p2p: Arc<p2panda::Node>, store: T::Store) -> Self {
        Self {
            p2p,
            store,
            open: Mutex::default(),
        }
    }

    /// Starts syncing `topic` and applying the operations that arrive on it.
    /// Does nothing if the topic is already open.
    pub(crate) async fn open(&self, topic: T) -> anyhow::Result<()> {
        let mut open = self.open.lock().await;
        if open.contains_key(&topic.id()) {
            return Ok(());
        }
        let id = topic.id();
        let (publisher, operations) = self.p2p.stream::<T::Op>(id).await?;
        let apply_lock = Arc::<Mutex<()>>::default();
        let task = tokio::spawn(apply_operations(
            operations,
            topic,
            self.store.clone(),
            apply_lock.clone(),
        ));
        open.insert(
            id,
            OpenTopic {
                publisher,
                apply_lock,
                task: task.abort_handle(),
            },
        );
        Ok(())
    }

    /// Publishes `op` and applies it, so a read right after this returns
    /// sees the write. Fails if the topic is not open.
    pub(crate) async fn publish(&self, topic: &T, op: T::Op) -> anyhow::Result<()> {
        let (publisher, apply_lock) = {
            let open = self.open.lock().await;
            let open_topic = open
                .get(&topic.id())
                .ok_or_else(|| anyhow::anyhow!("{topic:?} is not open"))?;
            (open_topic.publisher.clone(), open_topic.apply_lock.clone())
        };
        let published = publisher.publish(op.clone()).await?.await?;
        let _applying = apply_lock.lock().await;
        topic.apply(&self.store, published.header(), &op).await
    }

    /// Stops syncing and applying `topic`.
    pub(crate) async fn close(&self, topic: &T) -> anyhow::Result<()> {
        let closed = self.open.lock().await.remove(&topic.id());
        if let Some(open_topic) = closed {
            open_topic.task.abort();
            open_topic.publisher.close().await?;
        }
        Ok(())
    }
}

/// Applies every operation that arrives on a topic, whoever wrote it, and
/// acks it so p2panda does not replay it at the next start.
async fn apply_operations<T: Topic>(
    mut operations: StreamSubscription<T::Op>,
    topic: T,
    store: T::Store,
    apply_lock: Arc<Mutex<()>>,
) {
    while let Some(event) = operations.next().await {
        let StreamEvent::Processed { operation, .. } = event else {
            continue;
        };
        let _applying = apply_lock.lock().await;
        let header = operation.processed().header();
        match topic.apply(&store, header, operation.message()).await {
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
