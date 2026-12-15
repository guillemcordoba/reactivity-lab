import { invoke } from '@tauri-apps/api/core';

import type { Profile, ProjectId, ProjectSummary, Task, TaskId } from './types';

/** The Tauri commands in src-tauri/src/commands.rs, typed. */
export const client = {
	myProfile: () => invoke<Profile | null>('my_profile'),
	setMyProfile: (profile: Profile) =>
		invoke<void>('set_my_profile', { profile }),

	projects: () => invoke<ProjectSummary[]>('projects'),
	createProject: (name: string) =>
		invoke<ProjectId>('create_project', { name }),
	joinProject: (projectId: ProjectId) =>
		invoke<void>('join_project', { projectId }),
	leaveProject: (projectId: ProjectId) =>
		invoke<void>('leave_project', { projectId }),
	renameProject: (projectId: ProjectId, name: string) =>
		invoke<void>('rename_project', { projectId, name }),

	tasks: (projectId: ProjectId) => invoke<Task[]>('tasks', { projectId }),
	addTask: (projectId: ProjectId, text: string) =>
		invoke<TaskId>('add_task', { projectId, text }),
	updateTask: (projectId: ProjectId, taskId: TaskId, text: string) =>
		invoke<void>('update_task', { projectId, taskId, text }),
	deleteTask: (projectId: ProjectId, taskId: TaskId) =>
		invoke<void>('delete_task', { projectId, taskId }),
};
