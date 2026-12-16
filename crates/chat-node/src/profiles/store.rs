use p2panda::VerifyingKey;
use sqlx::SqlitePool;
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;

use super::{Profile, ProfileEvent};

const EVENTS_KEPT_FOR_A_SLOW_SUBSCRIBER: usize = 1024;

/// The profiles this node has applied. A write that changes something
/// announces it.
#[derive(Clone)]
pub(crate) struct ProfilesStore {
    pool: SqlitePool,
    events: broadcast::Sender<ProfileEvent>,
}

impl ProfilesStore {
    pub(crate) async fn create(pool: &SqlitePool) -> anyhow::Result<Self> {
        sqlx::raw_sql(
            "CREATE TABLE IF NOT EXISTS profiles (
                owner TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                version TEXT NOT NULL
            )",
        )
        .execute(pool)
        .await?;
        Ok(Self {
            pool: pool.clone(),
            events: broadcast::channel(EVENTS_KEPT_FOR_A_SLOW_SUBSCRIBER).0,
        })
    }

    pub(super) fn events(&self) -> BroadcastStream<ProfileEvent> {
        BroadcastStream::new(self.events.subscribe())
    }

    pub(super) async fn get(&self, owner: VerifyingKey) -> anyhow::Result<Option<Profile>> {
        let name: Option<(String,)> = sqlx::query_as("SELECT name FROM profiles WHERE owner = ?")
            .bind(owner.to_string())
            .fetch_optional(&self.pool)
            .await?;
        Ok(name.map(|(name,)| Profile { name }))
    }

    /// Last writer wins.
    pub(super) async fn set(
        &self,
        owner: VerifyingKey,
        profile: &Profile,
        written: &str,
    ) -> anyhow::Result<()> {
        let written = sqlx::query(
            "INSERT INTO profiles (owner, name, version) VALUES (?1, ?2, ?3)
             ON CONFLICT (owner) DO UPDATE SET name = ?2, version = ?3
             WHERE ?3 > profiles.version",
        )
        .bind(owner.to_string())
        .bind(&profile.name)
        .bind(written)
        .execute(&self.pool)
        .await?
        .rows_affected();
        if written > 0 {
            let _no_subscribers = self.events.send(ProfileEvent::ProfileSet {
                profile: profile.clone(),
            });
        }
        Ok(())
    }
}
