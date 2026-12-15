//! What goes on the wire for a profile topic.

use p2panda::VerifyingKey;
use serde::{Deserialize, Serialize};

use super::Profile;
use crate::topic::Topic;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) enum ProfileOp {
    SetProfile(Profile),
}

pub(super) fn profile_topic(owner: VerifyingKey) -> Topic<ProfileOp> {
    Topic::derive(&[b"profile:", owner.as_bytes()])
}
