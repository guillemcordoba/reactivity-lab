//! Profiles: each node publishes its own on a topic derived from its key.

pub(crate) mod apply;
pub(crate) mod ops;
mod table;

use std::sync::Arc;

use futures::Stream;
use serde::{Deserialize, Serialize};

use self::apply::ProfilesReducer;
use self::ops::{ProfileOp, profile_topic};
use self::table::ProfilesTable;
use crate::events::{Events, MissedEvents};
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

#[derive(Clone)]
pub struct Profiles {
    node: Arc<Node>,
    table: ProfilesTable,
    events: Events<ProfileEvent>,
}

impl Profiles {
    pub(crate) async fn open(node: &Arc<Node>) -> anyhow::Result<Self> {
        let table = ProfilesTable::create(node.db()).await?;
        let events = Events::new();
        let reducer = ProfilesReducer {
            owner: node.me(),
            table: table.clone(),
            events: events.clone(),
        };
        node.open_topic(profile_topic(node.me()), reducer).await?;
        Ok(Self {
            node: node.clone(),
            table,
            events,
        })
    }

    /// `None` until a profile has been created.
    pub async fn my_profile(&self) -> anyhow::Result<Option<Profile>> {
        self.table.get(self.node.me()).await
    }

    /// Creates the profile, or replaces it.
    pub async fn set_my_profile(&self, profile: Profile) -> anyhow::Result<()> {
        let my_topic = profile_topic(self.node.me());
        self.node
            .publish(my_topic, ProfileOp::SetProfile(profile))
            .await
    }

    pub fn events(
        &self,
    ) -> impl Stream<Item = Result<ProfileEvent, MissedEvents>> + Send + 'static + use<> {
        self.events.subscribe()
    }
}
