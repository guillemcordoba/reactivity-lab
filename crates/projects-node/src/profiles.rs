//! Profiles: each node publishes its own on a topic derived from its key.

use futures::Stream;
use p2panda::VerifyingKey;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::events::{Events, MissedEvents};
use crate::topic::Topic;
use crate::topics::{OpVersion, OpenTopic, Reducer, Topics};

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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ProfileOp {
    SetProfile(Profile),
}

fn profile_topic(owner: VerifyingKey) -> Topic<ProfileOp> {
    Topic::derive(&[b"profile:", owner.as_bytes()])
}

#[derive(Clone)]
pub struct Profiles {
    me: VerifyingKey,
    table: ProfilesTable,
    my_topic: OpenTopic<ProfileOp>,
    events: Events<ProfileEvent>,
}

impl Profiles {
    pub(crate) async fn open(
        topics: &Topics,
        pool: &SqlitePool,
        me: VerifyingKey,
    ) -> anyhow::Result<Self> {
        let table = ProfilesTable::create(pool).await?;
        let events = Events::new();
        let reducer = ProfilesReducer {
            owner: me,
            table: table.clone(),
            events: events.clone(),
        };
        let my_topic = topics.open(profile_topic(me), reducer).await?;
        Ok(Self {
            me,
            table,
            my_topic,
            events,
        })
    }

    /// `None` until a profile has been created.
    pub async fn my_profile(&self) -> anyhow::Result<Option<Profile>> {
        self.table.get(self.me).await
    }

    /// Creates the profile, or replaces it.
    pub async fn set_my_profile(&self, profile: Profile) -> anyhow::Result<()> {
        self.my_topic.publish(ProfileOp::SetProfile(profile)).await
    }

    pub fn events(
        &self,
    ) -> impl Stream<Item = Result<ProfileEvent, MissedEvents>> + Send + 'static + use<> {
        self.events.subscribe()
    }
}

struct ProfilesReducer {
    owner: VerifyingKey,
    table: ProfilesTable,
    events: Events<ProfileEvent>,
}

impl Reducer<ProfileOp> for ProfilesReducer {
    async fn apply(
        &self,
        _topic: Topic<ProfileOp>,
        op: &ProfileOp,
        version: OpVersion,
    ) -> anyhow::Result<()> {
        let ProfileOp::SetProfile(profile) = op;
        if self.table.set(self.owner, profile, &version).await? {
            self.events.announce(ProfileEvent::ProfileSet {
                profile: profile.clone(),
            });
        }
        Ok(())
    }
}

#[derive(Clone)]
struct ProfilesTable {
    pool: SqlitePool,
}

impl ProfilesTable {
    async fn create(pool: &SqlitePool) -> anyhow::Result<Self> {
        sqlx::raw_sql(
            "CREATE TABLE IF NOT EXISTS profiles (
                owner TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                version TEXT NOT NULL
            )",
        )
        .execute(pool)
        .await?;
        Ok(Self { pool: pool.clone() })
    }

    async fn get(&self, owner: VerifyingKey) -> anyhow::Result<Option<Profile>> {
        let name: Option<(String,)> = sqlx::query_as("SELECT name FROM profiles WHERE owner = ?")
            .bind(owner.to_string())
            .fetch_optional(&self.pool)
            .await?;
        Ok(name.map(|(name,)| Profile { name }))
    }

    /// Last writer wins. Returns whether this write was the last.
    async fn set(
        &self,
        owner: VerifyingKey,
        profile: &Profile,
        version: &OpVersion,
    ) -> anyhow::Result<bool> {
        let written = sqlx::query(
            "INSERT INTO profiles (owner, name, version) VALUES (?1, ?2, ?3)
             ON CONFLICT (owner) DO UPDATE SET name = ?2, version = ?3
             WHERE ?3 > profiles.version",
        )
        .bind(owner.to_string())
        .bind(&profile.name)
        .bind(version.as_str())
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(written > 0)
    }
}
