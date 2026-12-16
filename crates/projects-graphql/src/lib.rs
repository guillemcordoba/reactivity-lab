//! The node's domain handles as one GraphQL schema: a query per read and a
//! mutation per write, each mutation returning what it wrote. There are no
//! subscriptions: the frontend runs a query again when the node's Tauri
//! event for that handle fires.

use std::sync::Arc;

use async_graphql::{
    Context, EmptySubscription, Error, ID, InputObject, Object, Result, Schema, SimpleObject,
};
use projects_node::Node;
use projects_node::projects::{ProjectHandle, ProjectId, ProjectSummary, TaskId};

pub type ProjectsSchema = Schema<QueryRoot, MutationRoot, EmptySubscription>;

pub fn build_schema(node: Arc<Node>) -> ProjectsSchema {
    Schema::build(QueryRoot, MutationRoot, EmptySubscription)
        .data(node)
        .finish()
}

/// The schema in SDL, for the frontend's code generator. Building it needs
/// no node.
pub fn sdl() -> String {
    Schema::build(QueryRoot, MutationRoot, EmptySubscription)
        .finish()
        .sdl()
}

#[derive(SimpleObject)]
pub struct Profile {
    name: String,
}

#[derive(InputObject)]
pub struct ProfileInput {
    name: String,
}

#[derive(SimpleObject)]
pub struct Project {
    id: ID,
    name: String,
}

#[derive(SimpleObject)]
pub struct Task {
    id: ID,
    project_id: ID,
    text: String,
}

impl From<projects_node::profiles::Profile> for Profile {
    fn from(profile: projects_node::profiles::Profile) -> Self {
        Self { name: profile.name }
    }
}

impl From<ProjectSummary> for Project {
    fn from(project: ProjectSummary) -> Self {
        Self {
            id: ID(project.id.to_string()),
            name: project.name,
        }
    }
}

impl From<projects_node::projects::Task> for Task {
    fn from(task: projects_node::projects::Task) -> Self {
        Self {
            id: ID(task.id.to_string()),
            project_id: ID(task.project_id.to_string()),
            text: task.text,
        }
    }
}

/// Keeps every cause of the error, not only the outermost.
fn graphql_error(err: anyhow::Error) -> Error {
    Error::new(format!("{err:#}"))
}

fn node<'a>(ctx: &Context<'a>) -> &'a Arc<Node> {
    ctx.data_unchecked::<Arc<Node>>()
}

fn project_id(id: ID) -> ProjectId {
    ProjectId::from(id.0)
}

pub struct QueryRoot;

#[Object(name = "Query")]
impl QueryRoot {
    /// `null` until a profile has been created.
    async fn my_profile(&self, ctx: &Context<'_>) -> Result<Option<Profile>> {
        let profile = node(ctx).profiles().my_profile().await;
        Ok(profile.map_err(graphql_error)?.map(Profile::from))
    }

    /// The projects this node is in.
    async fn projects(&self, ctx: &Context<'_>) -> Result<Vec<Project>> {
        let projects = node(ctx).projects().await.map_err(graphql_error)?;
        Ok(projects.into_iter().map(Project::from).collect())
    }

    /// Fails if this node is not in the project.
    async fn tasks(&self, ctx: &Context<'_>, project_id: ID) -> Result<Vec<Task>> {
        let project_handle = node(ctx).project(self::project_id(project_id)).await;
        let tasks = project_handle.map_err(graphql_error)?.tasks().await;
        Ok(tasks
            .map_err(graphql_error)?
            .into_iter()
            .map(Task::from)
            .collect())
    }
}

/// What a mutation returns: the project as this node now has it. A write is
/// readable as soon as it returns, so this sees it.
async fn read_project(node: &Node, project_id: &ProjectId) -> Result<Project> {
    let projects = node.projects().await.map_err(graphql_error)?;
    let project = projects
        .into_iter()
        .find(|project| &project.id == project_id);
    let project = project.ok_or_else(|| Error::new(format!("not in project {project_id}")))?;
    Ok(project.into())
}

/// What a mutation returns: the task as this node now has it.
async fn read_task(project_handle: &ProjectHandle, task_id: &TaskId) -> Result<Task> {
    let tasks = project_handle.tasks().await.map_err(graphql_error)?;
    let task = tasks.into_iter().find(|task| &task.id == task_id);
    Ok(task
        .ok_or_else(|| Error::new(format!("no task {task_id}")))?
        .into())
}

async fn project_handle(ctx: &Context<'_>, project_id: ID) -> Result<ProjectHandle> {
    let project_handle = node(ctx).project(self::project_id(project_id)).await;
    project_handle.map_err(graphql_error)
}

/// Each mutation returns what it wrote, or the id of what it removed.
pub struct MutationRoot;

#[Object(name = "Mutation")]
impl MutationRoot {
    async fn set_my_profile(&self, ctx: &Context<'_>, profile: ProfileInput) -> Result<Profile> {
        let profiles_handle = node(ctx).profiles();
        let profile = projects_node::profiles::Profile { name: profile.name };
        let set = profiles_handle.set_my_profile(profile).await;
        set.map_err(graphql_error)?;
        let profile = profiles_handle.my_profile().await.map_err(graphql_error)?;
        let profile =
            profile.ok_or_else(|| Error::new("the profile was set but cannot be read"))?;
        Ok(profile.into())
    }

    async fn create_project(&self, ctx: &Context<'_>, name: String) -> Result<Project> {
        let project_handle = node(ctx).create_project(name).await;
        let project_handle = project_handle.map_err(graphql_error)?;
        read_project(node(ctx), project_handle.id()).await
    }

    /// The project's name is empty until a peer that has it is found.
    async fn join_project(&self, ctx: &Context<'_>, project_id: ID) -> Result<Project> {
        let project_id = self::project_id(project_id);
        let joined = node(ctx).join_project(project_id.clone()).await;
        joined.map_err(graphql_error)?;
        read_project(node(ctx), &project_id).await
    }

    async fn leave_project(&self, ctx: &Context<'_>, project_id: ID) -> Result<ID> {
        let left = node(ctx)
            .leave_project(self::project_id(project_id.clone()))
            .await;
        left.map_err(graphql_error)?;
        Ok(project_id)
    }

    async fn rename_project(
        &self,
        ctx: &Context<'_>,
        project_id: ID,
        name: String,
    ) -> Result<Project> {
        let project_handle = project_handle(ctx, project_id).await?;
        project_handle.rename(name).await.map_err(graphql_error)?;
        read_project(node(ctx), project_handle.id()).await
    }

    async fn add_task(&self, ctx: &Context<'_>, project_id: ID, text: String) -> Result<Task> {
        let project_handle = project_handle(ctx, project_id).await?;
        let task_id = project_handle.add_task(text).await.map_err(graphql_error)?;
        read_task(&project_handle, &task_id).await
    }

    async fn update_task(
        &self,
        ctx: &Context<'_>,
        project_id: ID,
        task_id: ID,
        text: String,
    ) -> Result<Task> {
        let project_handle = project_handle(ctx, project_id).await?;
        let task_id = TaskId::from(task_id.0);
        let updated = project_handle.update_task(task_id.clone(), text).await;
        updated.map_err(graphql_error)?;
        read_task(&project_handle, &task_id).await
    }

    async fn delete_task(&self, ctx: &Context<'_>, project_id: ID, task_id: ID) -> Result<ID> {
        let project_handle = project_handle(ctx, project_id).await?;
        let deleted = project_handle
            .delete_task(TaskId::from(task_id.0.clone()))
            .await;
        deleted.map_err(graphql_error)?;
        Ok(task_id)
    }
}
