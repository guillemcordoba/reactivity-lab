import { listen } from '@tauri-apps/api/event';

import { mutate, query } from '$lib/graphql-client';
import { graphql } from '$lib/gql';

import type {
	ProjectEvent,
	ProjectId,
	ProjectSummary,
	ProjectsEvent,
	Task,
	TaskId,
} from './types';

const Projects = graphql(`
	query Projects {
		projects {
			id
			name
		}
	}
`);

const Tasks = graphql(`
	query Tasks($projectId: ID!) {
		tasks(projectId: $projectId) {
			id
			projectId
			text
		}
	}
`);

const CreateProject = graphql(`
	mutation CreateProject($name: String!) {
		createProject(name: $name) {
			id
			name
		}
	}
`);

const JoinProject = graphql(`
	mutation JoinProject($projectId: ID!) {
		joinProject(projectId: $projectId) {
			id
			name
		}
	}
`);

const LeaveProject = graphql(`
	mutation LeaveProject($projectId: ID!) {
		leaveProject(projectId: $projectId)
	}
`);

const RenameProject = graphql(`
	mutation RenameProject($projectId: ID!, $name: String!) {
		renameProject(projectId: $projectId, name: $name) {
			id
			name
		}
	}
`);

const AddTask = graphql(`
	mutation AddTask($projectId: ID!, $text: String!) {
		addTask(projectId: $projectId, text: $text) {
			id
			projectId
			text
		}
	}
`);

const UpdateTask = graphql(`
	mutation UpdateTask($projectId: ID!, $taskId: ID!, $text: String!) {
		updateTask(projectId: $projectId, taskId: $taskId, text: $text) {
			id
			projectId
			text
		}
	}
`);

const DeleteTask = graphql(`
	mutation DeleteTask($projectId: ID!, $taskId: ID!) {
		deleteTask(projectId: $projectId, taskId: $taskId)
	}
`);

// GraphQL ids are plain strings: the casts put the brands back.

/** The project operations, typed from the schema, and the events the
 * backend forwards for the projects and project handles. */
export const projectCommands = {
	projects: async () =>
		(await query(Projects, {})).projects as ProjectSummary[],
	createProject: async (name: string) =>
		(await mutate(CreateProject, { name })).createProject as ProjectSummary,
	joinProject: async (projectId: ProjectId) =>
		(await mutate(JoinProject, { projectId })).joinProject as ProjectSummary,
	leaveProject: async (projectId: ProjectId) =>
		(await mutate(LeaveProject, { projectId })).leaveProject as ProjectId,
	renameProject: async (projectId: ProjectId, name: string) =>
		(await mutate(RenameProject, { projectId, name }))
			.renameProject as ProjectSummary,

	tasks: async (projectId: ProjectId) =>
		(await query(Tasks, { projectId })).tasks as Task[],
	addTask: async (projectId: ProjectId, text: string) =>
		(await mutate(AddTask, { projectId, text })).addTask as Task,
	updateTask: async (projectId: ProjectId, taskId: TaskId, text: string) =>
		(await mutate(UpdateTask, { projectId, taskId, text })).updateTask as Task,
	deleteTask: async (projectId: ProjectId, taskId: TaskId) =>
		(await mutate(DeleteTask, { projectId, taskId })).deleteTask as TaskId,

	listenToProjects: (handler: (event: ProjectsEvent) => void) =>
		listen<ProjectsEvent>('projects', ({ payload }) => handler(payload)),
	listenToProject: (
		projectId: ProjectId,
		handler: (event: ProjectEvent) => void,
	) =>
		listen<ProjectEvent>(`project:${projectId}`, ({ payload }) =>
			handler(payload),
		),
};
