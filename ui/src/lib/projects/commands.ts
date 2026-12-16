import { invoke } from '@tauri-apps/api/core';

import { listen } from '@tauri-apps/api/event';

import type {
	ProjectEvent,
	ProjectId,
	ProjectSummary,
	ProjectsEvent,
	Task,
	TaskId,
} from './types';

/** The project commands in src-tauri/src/commands.rs, typed, and the events
 * the backend forwards for the projects and project handles. */
export const projectCommands = {
	projects: () => invoke<ProjectSummary[]>('projects'),
	createProject: (name: string) =>
		invoke<ProjectSummary>('create_project', { name }),
	joinProject: (projectId: ProjectId) =>
		invoke<ProjectSummary>('join_project', { projectId }),
	leaveProject: (projectId: ProjectId) =>
		invoke<ProjectId>('leave_project', { projectId }),
	renameProject: (projectId: ProjectId, name: string) =>
		invoke<ProjectSummary>('rename_project', { projectId, name }),

	tasks: (projectId: ProjectId) => invoke<Task[]>('tasks', { projectId }),
	task: (projectId: ProjectId, taskId: TaskId) =>
		invoke<Task | null>('task', { projectId, taskId }),
	addTask: (projectId: ProjectId, text: string) =>
		invoke<Task>('add_task', { projectId, text }),
	updateTask: (projectId: ProjectId, taskId: TaskId, text: string) =>
		invoke<Task>('update_task', { projectId, taskId, text }),
	deleteTask: (projectId: ProjectId, taskId: TaskId) =>
		invoke<TaskId>('delete_task', { projectId, taskId }),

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
