use futures::Stream;

use crate::events::{MissedEvents, ProfileEvent, event_stream};
use crate::model::Profile;
use crate::node::TodoNode;
use crate::ops::ProfileOp;

/// Profiles, of which a node only holds its own.
#[derive(Clone)]
pub struct Profiles {
    node: TodoNode,
}

impl Profiles {
    pub(crate) fn new(node: TodoNode) -> Self {
        Self { node }
    }

    /// `None` until a profile has been created.
    pub async fn my_profile(&self) -> anyhow::Result<Option<Profile>> {
        self.node.projection().profile(self.node.me()).await
    }

    /// Creates the profile, or replaces it.
    pub async fn set_my_profile(&self, profile: Profile) -> anyhow::Result<()> {
        self.node
            .my_profile_topic()
            .publish(ProfileOp::SetProfile(profile))
            .await
    }

    pub fn events(
        &self,
    ) -> impl Stream<Item = Result<ProfileEvent, MissedEvents>> + Send + 'static {
        event_stream(&self.node.my_profile_topic().events)
    }
}
