//! Forwards the domain handles' events to the webview as Tauri events, one
//! event name per handle.

use std::collections::HashMap;
use std::sync::Arc;

use futures::{Stream, StreamExt};
use projects_node::Node;
use projects_node::projects::{ProjectId, ProjectsEvent};
use serde::Serialize;
use tauri::async_runtime::JoinHandle;
use tauri::{AppHandle, Emitter};
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;

const PROFILES: &str = "profiles";
const PROJECTS: &str = "projects";

fn project_handle(project_id: &ProjectId) -> String {
    format!("project:{project_id}")
}

/// What goes out under a handle's event name: one of its events, or
/// `{ "type": "missed" }` when it fell behind and dropped some, so that
/// whatever a reader holds must be loaded again.
#[derive(Clone, Serialize)]
#[serde(untagged)]
enum Payload<E> {
    Event(E),
    Missed(Missed),
}

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Missed {
    Missed,
}

/// Emits a handle's event under the handle's own name.
fn emit<E: Serialize + Clone>(
    app: &AppHandle,
    handle: &str,
    event: Result<E, BroadcastStreamRecvError>,
) {
    let payload = match event {
        Ok(event) => Payload::Event(event),
        Err(BroadcastStreamRecvError::Lagged(_)) => Payload::Missed(Missed::Missed),
    };
    if let Err(err) = app.emit(handle, payload) {
        tracing::error!(%err, handle, "failed to emit event");
    }
}

async fn forward<E: Serialize + Clone>(
    app: AppHandle,
    handle: String,
    events: impl Stream<Item = Result<E, BroadcastStreamRecvError>>,
) {
    let mut events = std::pin::pin!(events);
    while let Some(event) = events.next().await {
        emit(&app, &handle, event);
    }
}

/// Tauri events go to every listener, so the backend cannot tell which
/// projects the webview is looking at: it forwards the events of every
/// project this node is in, from when it joins until it leaves.
struct ProjectForwarders {
    app: AppHandle,
    node: Arc<Node>,
    forwarding: HashMap<ProjectId, JoinHandle<()>>,
}

impl ProjectForwarders {
    async fn start(&mut self, project_id: ProjectId) {
        if self.forwarding.contains_key(&project_id) {
            return;
        }
        let project = match self.node.project(project_id.clone()).await {
            Ok(project) => project,
            Err(err) => return tracing::error!(%err, "failed to forward project events"),
        };
        let forwarder = tauri::async_runtime::spawn(forward(
            self.app.clone(),
            project_handle(&project_id),
            project.events(),
        ));
        self.forwarding.insert(project_id, forwarder);
    }

    fn stop(&mut self, project_id: &ProjectId) {
        if let Some(forwarder) = self.forwarding.remove(project_id) {
            forwarder.abort();
        }
    }
}

async fn forward_projects_events(app: AppHandle, node: Arc<Node>) -> anyhow::Result<()> {
    let mut events = node.projects_events();
    let mut forwarders = ProjectForwarders {
        app: app.clone(),
        node: node.clone(),
        forwarding: HashMap::new(),
    };
    for project in node.projects().await? {
        forwarders.start(project.id).await;
    }

    while let Some(event) = events.next().await {
        match &event {
            Ok(ProjectsEvent::ProjectUpserted { project }) => {
                forwarders.start(project.id.clone()).await
            }
            Ok(ProjectsEvent::ProjectRemoved { project_id }) => forwarders.stop(project_id),
            Err(BroadcastStreamRecvError::Lagged(_)) => {}
        }
        emit(&app, PROJECTS, event);
    }
    Ok(())
}

pub fn forward_all_events(app: &AppHandle, node: &Arc<Node>) {
    tauri::async_runtime::spawn(forward(
        app.clone(),
        PROFILES.to_string(),
        node.profiles().events(),
    ));
    let (app, node) = (app.clone(), node.clone());
    tauri::async_runtime::spawn(async move {
        if let Err(err) = forward_projects_events(app, node).await {
            tracing::error!(%err, "stopped forwarding project events");
        }
    });
}
