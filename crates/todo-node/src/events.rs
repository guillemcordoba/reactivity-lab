//! What each domain handle announces. Like the topics, the events are typed
//! per handle: the profile never announces a todo, and the todo list never
//! announces a profile.

use futures::{Stream, StreamExt};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;

use crate::model::{Profile, Todo, TodoId};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ProfileEvent {
    ProfileSet { profile: Profile },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TodoListEvent {
    TodoUpserted { todo: Todo },
    TodoRemoved { todo_id: TodoId },
}

/// The subscriber fell too far behind and events were dropped: what it holds
/// may be stale, and it should read again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissedEvents;

pub(crate) fn event_stream<E: Clone + Send + 'static>(
    events: &broadcast::Sender<E>,
) -> impl Stream<Item = Result<E, MissedEvents>> + Send + use<E> {
    BroadcastStream::new(events.subscribe())
        .map(|event| event.map_err(|BroadcastStreamRecvError::Lagged(_)| MissedEvents))
}
