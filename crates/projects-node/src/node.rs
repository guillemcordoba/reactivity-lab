use std::path::{Path, PathBuf};

use p2panda::node::AckPolicy;
use p2panda::{Credentials, NetworkId};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};

use crate::profiles::Profiles;
use crate::projects::Projects;
use crate::topics::Topics;

pub struct NodeConfig {
    pub data_dir: PathBuf,
    /// Nodes only find and sync with nodes on the same network.
    pub network: String,
}

/// A p2panda node and the features built on it. Each feature owns its topics,
/// its table and its events; the node only wires them together.
#[derive(Clone)]
pub struct ProjectsNode {
    profiles: Profiles,
    projects: Projects,
}

impl ProjectsNode {
    pub async fn spawn(config: NodeConfig) -> anyhow::Result<Self> {
        let data_dir = config.data_dir;
        tokio::fs::create_dir_all(&data_dir).await?;
        let credentials = load_or_create_credentials(&data_dir.join("credentials.json")).await?;
        let me = credentials.verifying_key();
        let database_url = format!(
            "sqlite://{}?mode=rwc",
            data_dir.join("p2panda.sqlite").display()
        );

        let p2p = p2panda::builder()
            .credentials(credentials)
            .database_url(&database_url)
            .network_id(network_id(&config.network))
            // Topics ack an operation once its reducer has applied it.
            .ack_policy(AckPolicy::Explicit)
            .spawn()
            .await?;
        let topics = Topics::new(p2p);
        let projection = open_projection(&data_dir.join("projection.sqlite")).await?;

        Ok(Self {
            profiles: Profiles::open(&topics, &projection, me).await?,
            projects: Projects::open(&topics, &projection).await?,
        })
    }

    pub fn profiles(&self) -> &Profiles {
        &self.profiles
    }

    pub fn projects(&self) -> &Projects {
        &self.projects
    }
}

async fn open_projection(path: &Path) -> anyhow::Result<SqlitePool> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    Ok(SqlitePool::connect_with(options).await?)
}

fn network_id(network: &str) -> NetworkId {
    p2panda::Hash::digest(network.as_bytes()).into()
}

async fn load_or_create_credentials(path: &Path) -> anyhow::Result<Credentials> {
    if let Ok(json) = tokio::fs::read(path).await {
        return Ok(serde_json::from_slice(&json)?);
    }
    let credentials = Credentials::generate();
    tokio::fs::write(path, serde_json::to_vec(&credentials)?).await?;
    Ok(credentials)
}
