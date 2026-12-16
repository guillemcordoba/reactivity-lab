//! Forwards the domain handles' events to the webview as Tauri events, one
//! event name per handle.

use std::collections::HashMap;
use std::sync::Arc;

use futures::{Stream, StreamExt};
use projects_node::Node;
use projects_node::projects::{ProjectEvent, ProjectId, ProjectsEvent, TaskId};
use serde::Serialize;
use tauri::async_runtime::JoinHandle;
use tauri::{AppHandle, Emitter};
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;

const PROFILES: &str = "profiles";
const PROJECTS: &str = "projects";

fn project_handle(project_id: &ProjectId) -> String {
    format!("project:{project_id}")
}

/// Emits a handle's event under the handle's own name. Events are assumed
/// not to be lost: a handle that falls behind only logs it.
fn emit<E: Serialize + Clone>(
    app: &AppHandle,
    handle: &str,
    event: Result<E, BroadcastStreamRecvError>,
) {
    let event = match event {
        Ok(event) => event,
        Err(BroadcastStreamRecvError::Lagged(missed)) => {
            return tracing::error!(handle, missed, "events were dropped");
        }
    };
    if let Err(err) = app.emit(handle, event) {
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

/// What a project's Tauri event carries: only which task changed, whether
/// it was added, changed or removed. The webview reads that task again.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TaskChanged {
    task_id: TaskId,
}

impl From<ProjectEvent> for TaskChanged {
    fn from(event: ProjectEvent) -> Self {
        let task_id = match event {
            ProjectEvent::TaskUpserted { task } => task.id,
            ProjectEvent::TaskRemoved { task_id, .. } => task_id,
        };
        Self { task_id }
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
            project.events().map(|event| event.map(TaskChanged::from)),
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
