use std::fmt;
use std::future::Future;

use p2panda::operation::Header;
use serde::Serialize;
use serde::de::DeserializeOwned;

/// One kind of topic: what its operations are, where they are applied, and
/// how. A value of the type is one topic of that kind.
pub(crate) trait Topic: Clone + fmt::Debug + Send + Sync + 'static {
    type Op: Serialize + DeserializeOwned + Clone + fmt::Debug + Send + Sync + 'static;
    type Store: Clone + Send + Sync + 'static;

    /// Every node derives the same id for the same topic.
    fn id(&self) -> p2panda::Topic;

    /// Applies one operation of this topic, whoever wrote it: this node or a
    /// peer. The header says who wrote it and when. How concurrent
    /// operations merge is each kind's own choice.
    ///
    /// The same operation can be applied more than once: when it is
    /// published and again when it comes back through the topic, and again
    /// after a crash. A second time must change nothing.
    fn apply(
        &self,
        store: &Self::Store,
        header: &Header,
        op: &Self::Op,
    ) -> impl Future<Output = anyhow::Result<()>> + Send;
}

/// Each kind starts `parts` with its own prefix, so two kinds never share an id.
pub(crate) fn derive_topic_id(parts: &[&[u8]]) -> p2panda::Topic {
    p2panda::Hash::digest(parts.concat()).into()
}
