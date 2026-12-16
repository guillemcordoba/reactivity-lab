//! Profiles: each node publishes its own on a topic derived from its key.

pub(crate) mod store;
pub(crate) mod topic;

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio_stream::wrappers::BroadcastStream;

use self::topic::{ProfileOp, ProfileTopic};
use crate::node::Node;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ProfileEvent {
    ProfileSet { profile: Profile },
}

impl Node {
    pub fn profiles(self: &Arc<Self>) -> ProfilesHandle {
        ProfilesHandle {
            node: self.clone(),
            topic: ProfileTopic(self.me()),
        }
    }

    pub(crate) async fn open_my_profile(&self) -> anyhow::Result<()> {
        self.profile_topics.open(ProfileTopic(self.me())).await
    }
}

/// Reads and writes the topic of this node's own profile.
#[derive(Clone)]
pub struct ProfilesHandle {
    node: Arc<Node>,
    topic: ProfileTopic,
}

impl ProfilesHandle {
    /// `None` until a profile has been created.
    pub async fn my_profile(&self) -> anyhow::Result<Option<Profile>> {
        self.node.profiles_store.get(self.topic.0).await
    }

    /// Creates the profile, or replaces it.
    pub async fn set_my_profile(&self, profile: Profile) -> anyhow::Result<()> {
        self.node
            .profile_topics
            .publish(&self.topic, ProfileOp::SetProfile(profile))
            .await
    }

    pub fn events(&self) -> BroadcastStream<ProfileEvent> {
        self.node.profiles_store.events()
    }
}
