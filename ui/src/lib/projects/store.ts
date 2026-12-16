import { createContext } from 'svelte';

import type { FetchedOnce } from '$lib/fetched-once.svelte';

import type { ProjectId, ProjectSummary, Task, TaskId } from './types';

/** The projects this node is in. Mirrors the node's project methods. */
export interface ProjectsStore {
	readonly projects: FetchedOnce<ProjectSummary[]>;
	/** The same store for the same id, until this node leaves the project. */
	project(projectId: ProjectId): ProjectStore;
	createProject(name: string): Promise<ProjectId>;
	joinProject(projectId: ProjectId): Promise<void>;
	leaveProject(projectId: ProjectId): Promise<void>;
}

/** One project this node is in. Mirrors `ProjectHandle`. */
export interface ProjectStore {
	readonly id: ProjectId;
	readonly tasks: FetchedOnce<Task[]>;
	rename(name: string): Promise<void>;
	addTask(text: string): Promise<TaskId>;
	updateTask(taskId: TaskId, text: string): Promise<void>;
	deleteTask(taskId: TaskId): Promise<void>;
}

export const [getProjectsStore, setProjectsStore] =
	createContext<ProjectsStore>();
