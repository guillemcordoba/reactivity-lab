use std::future::Future;

use p2panda::operation::Header;

use crate::topic::Op;

/// How a feature applies one operation of its topic, whoever wrote it: this
/// node or a peer. The header says who wrote it and when.
///
/// The same operation can be applied more than once: by `Node::publish` and
/// again when it comes back through the topic, and again after a crash. A
/// second time must change nothing.
pub trait Reducer<O: Op>: Send + Sync + 'static {
    fn apply(&self, header: &Header, op: &O) -> impl Future<Output = anyhow::Result<()>> + Send;
}

/// Sorts writes the same way on every node, whatever order they arrive in:
/// by timestamp, with the operation's hash breaking ties. When two writes
/// conflict, the one that sorts last wins.
pub(crate) fn write_order(header: &Header) -> String {
    let timestamp: u64 = header.extensions.timestamp().into();
    format!("{timestamp:020}-{}", header.hash())
}
