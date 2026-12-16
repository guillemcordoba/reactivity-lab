use p2panda::VerifyingKey;
use p2panda::operation::Header;
use serde::{Deserialize, Serialize};

use super::Profile;
use super::store::ProfilesStore;
use crate::topic::{Topic, derive_topic_id};

/// The topic its owner publishes their profile on.
#[derive(Clone, Debug)]
pub(crate) struct ProfileTopic(pub(super) VerifyingKey);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) enum ProfileOp {
    SetProfile(Profile),
}

impl Topic for ProfileTopic {
    type Op = ProfileOp;
    type Store = ProfilesStore;

    fn id(&self) -> p2panda::Topic {
        derive_topic_id(&[b"profile:", self.0.as_bytes()])
    }

    async fn apply(
        &self,
        store: &ProfilesStore,
        header: &Header,
        op: &ProfileOp,
    ) -> anyhow::Result<()> {
        let Self(owner) = self;
        let ProfileOp::SetProfile(profile) = op;
        store.set(*owner, profile, &last_write_wins(header)).await
    }
}

/// A profile merges by last write wins: of two concurrent writes, every node
/// keeps the one with the later timestamp, the operation's hash breaking ties.
fn last_write_wins(header: &Header) -> String {
    let timestamp: u64 = header.extensions.timestamp().into();
    format!("{timestamp:020}-{}", header.hash())
}
