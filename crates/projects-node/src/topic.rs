//! Topics typed by the operations they carry.
//!
//! A [`Topic<O>`] can only be opened as a stream of `O`. Publishing a task
//! operation on a profile topic does not compile.

use std::fmt;
use std::marker::PhantomData;

use serde::Serialize;
use serde::de::DeserializeOwned;

/// What a topic can carry: any type p2panda can encode and hand to a task.
pub trait Op: Serialize + DeserializeOwned + Clone + fmt::Debug + Send + Sync + 'static {}

impl<T> Op for T where T: Serialize + DeserializeOwned + Clone + fmt::Debug + Send + Sync + 'static {}

pub struct Topic<O> {
    id: p2panda::Topic,
    // `fn() -> O` keeps `Topic<O>` Send + Sync whatever `O` is.
    op: PhantomData<fn() -> O>,
}

impl<O> Topic<O> {
    /// The topic every node derives from the same `parts`. Each feature
    /// starts them with its own prefix, so two features never share an id.
    pub(crate) fn derive(parts: &[&[u8]]) -> Self {
        Self {
            id: p2panda::Hash::digest(parts.concat()).into(),
            op: PhantomData,
        }
    }

    pub(crate) fn untyped(&self) -> p2panda::Topic {
        self.id
    }
}

// Derives would require the same traits on `O`.
impl<O> Clone for Topic<O> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<O> Copy for Topic<O> {}

impl<O> fmt::Debug for Topic<O> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Topic<{}>({})", std::any::type_name::<O>(), self.id)
    }
}
