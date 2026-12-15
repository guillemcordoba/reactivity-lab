use p2panda::VerifyingKey;
use sqlx::SqlitePool;

use super::Profile;

#[derive(Clone)]
pub(super) struct ProfilesTable {
    pool: SqlitePool,
}

impl ProfilesTable {
    pub(super) async fn create(pool: &SqlitePool) -> anyhow::Result<Self> {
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

    pub(super) async fn get(&self, owner: VerifyingKey) -> anyhow::Result<Option<Profile>> {
        let name: Option<(String,)> = sqlx::query_as("SELECT name FROM profiles WHERE owner = ?")
            .bind(owner.to_string())
            .fetch_optional(&self.pool)
            .await?;
        Ok(name.map(|(name,)| Profile { name }))
    }

    /// Last writer wins. Returns whether this write was the last.
    pub(super) async fn set(
        &self,
        owner: VerifyingKey,
        profile: &Profile,
        written: &str,
    ) -> anyhow::Result<bool> {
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
        Ok(written > 0)
    }
}
