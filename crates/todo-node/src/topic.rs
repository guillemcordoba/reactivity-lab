//! Topics typed by what they carry.
//!
//! Every topic kind names its operation type, and a [`Topic<K>`] can only be
//! opened as a stream of `K::Op`. Publishing a todo operation on a profile
//! topic, or reading a profile out of the todo list, does not compile.

use std::fmt;
use std::marker::PhantomData;

use p2panda::VerifyingKey;
use serde::Serialize;
use serde::de::DeserializeOwned;

pub trait TopicKind: Send + Sync + 'static {
    type Op: Serialize + DeserializeOwned + Clone + fmt::Debug + Send + Sync + 'static;
}

pub mod kind {
    use super::TopicKind;
    use crate::ops::{ProfileOp, TodoListOp};

    /// One per node: the profile of whoever runs it.
    pub enum Profile {}

    impl TopicKind for Profile {
        type Op = ProfileOp;
    }

    /// One for the whole network: the todos everybody shares.
    pub enum TodoList {}

    impl TopicKind for TodoList {
        type Op = TodoListOp;
    }
}

pub struct Topic<K> {
    id: p2panda::Topic,
    // `fn() -> K` keeps `Topic<K>` Send + Sync whatever `K` is.
    kind: PhantomData<fn() -> K>,
}

impl<K> Topic<K> {
    fn new(id: p2panda::Topic) -> Self {
        Self {
            id,
            kind: PhantomData,
        }
    }

    pub fn untyped(&self) -> p2panda::Topic {
        self.id
    }
}

impl Topic<kind::Profile> {
    pub fn of(owner: VerifyingKey) -> Self {
        let digest = p2panda::Hash::digest([b"profile:".as_slice(), owner.as_bytes()].concat());
        Self::new(digest.into())
    }
}

impl Topic<kind::TodoList> {
    /// Every node derives the same id, so they all sync the same todo list.
    pub fn shared() -> Self {
        Self::new(p2panda::Hash::digest(b"todo-list").into())
    }
}

// Derives would require the same traits on `K`, which is never instantiated.
impl<K> Clone for Topic<K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K> Copy for Topic<K> {}

impl<K> fmt::Debug for Topic<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Topic<{}>({})", std::any::type_name::<K>(), self.id)
    }
}
