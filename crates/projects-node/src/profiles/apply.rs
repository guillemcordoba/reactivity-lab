use p2panda::VerifyingKey;
use p2panda::operation::Header;

use super::ProfileEvent;
use super::ops::ProfileOp;
use super::table::ProfilesTable;
use crate::events::Events;
use crate::reducer::Reducer;

pub(crate) struct ProfilesReducer {
    pub(super) owner: VerifyingKey,
    pub(super) table: ProfilesTable,
    pub(super) events: Events<ProfileEvent>,
}

impl Reducer<ProfileOp> for ProfilesReducer {
    async fn apply(&self, header: &Header, op: &ProfileOp) -> anyhow::Result<()> {
        let ProfileOp::SetProfile(profile) = op;
        let written = last_write_wins(header);
        if self.table.set(self.owner, profile, &written).await? {
            self.events.announce(ProfileEvent::ProfileSet {
                profile: profile.clone(),
            });
        }
        Ok(())
    }
}

/// A profile merges by last write wins: of two concurrent writes, every node
/// keeps the one with the later timestamp, the operation's hash breaking ties.
fn last_write_wins(header: &Header) -> String {
    let timestamp: u64 = header.extensions.timestamp().into();
    format!("{timestamp:020}-{}", header.hash())
}
