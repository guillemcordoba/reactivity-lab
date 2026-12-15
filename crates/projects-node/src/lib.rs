mod events;
mod node;
mod reducer;
mod topic;

pub mod profiles;
pub mod projects;

pub use events::MissedEvents;
pub use node::NodeConfig;

use node::Node;
use profiles::Profiles;
use projects::Projects;

/// A node with the features of this app opened on it. Each feature owns its
/// tables and its events, and publishes through the node.
#[derive(Clone)]
pub struct ProjectsNode {
    profiles: Profiles,
    projects: Projects,
}

impl ProjectsNode {
    pub async fn spawn(config: NodeConfig) -> anyhow::Result<Self> {
        let node = Node::spawn(config).await?;
        Ok(Self {
            profiles: Profiles::open(&node).await?,
            projects: Projects::open(&node).await?,
        })
    }

    pub fn profiles(&self) -> &Profiles {
        &self.profiles
    }

    pub fn projects(&self) -> &Projects {
        &self.projects
    }
}
