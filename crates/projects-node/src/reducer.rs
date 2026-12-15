use std::future::Future;

use p2panda::operation::Header;

use crate::topic::Op;

/// How a feature applies one operation of its topic, whoever wrote it: this
/// node or a peer. The header says who wrote it and when. How concurrent
/// operations merge is each feature's own choice.
///
/// The same operation can be applied more than once: by `Node::publish` and
/// again when it comes back through the topic, and again after a crash. A
/// second time must change nothing.
pub trait Reducer<O: Op>: Send + Sync + 'static {
    fn apply(&self, header: &Header, op: &O) -> impl Future<Output = anyhow::Result<()>> + Send;
}
