use p2panda::VerifyingKey;
use p2panda::operation::Header;

use super::ProfileEvent;
use super::ops::ProfileOp;
use super::table::ProfilesTable;
use crate::events::Events;
use crate::reducer::{Reducer, write_order};

pub(crate) struct ProfilesReducer {
    pub(super) owner: VerifyingKey,
    pub(super) table: ProfilesTable,
    pub(super) events: Events<ProfileEvent>,
}

impl Reducer<ProfileOp> for ProfilesReducer {
    async fn apply(&self, header: &Header, op: &ProfileOp) -> anyhow::Result<()> {
        let ProfileOp::SetProfile(profile) = op;
        let written = write_order(header);
        if self.table.set(self.owner, profile, &written).await? {
            self.events.announce(ProfileEvent::ProfileSet {
                profile: profile.clone(),
            });
        }
        Ok(())
    }
}
