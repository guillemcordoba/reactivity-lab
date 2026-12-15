use futures::{Stream, StreamExt};
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;

const CAPACITY: usize = 1024;

/// The subscriber fell too far behind and events were dropped: what it holds
/// may be stale, and it should read again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissedEvents;

/// What a feature announces to whoever is listening.
#[derive(Clone)]
pub(crate) struct Events<E> {
    sender: broadcast::Sender<E>,
}

impl<E: Clone + Send + 'static> Events<E> {
    pub fn new() -> Self {
        Self {
            sender: broadcast::channel(CAPACITY).0,
        }
    }

    pub fn announce(&self, event: E) {
        let _no_subscribers = self.sender.send(event);
    }

    pub fn subscribe(&self) -> impl Stream<Item = Result<E, MissedEvents>> + Send + use<E> {
        BroadcastStream::new(self.sender.subscribe())
            .map(|event| event.map_err(|BroadcastStreamRecvError::Lagged(_)| MissedEvents))
    }
}
