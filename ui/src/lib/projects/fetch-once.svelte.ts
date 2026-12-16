import { FetchedOnce } from '$lib/fetched-once.svelte';

import { projectCommands } from './commands';
import type { ProjectStore, ProjectsStore } from './store';
import type { ProjectId, ProjectSummary, Task } from './types';

/** Puts `item` in place of the one with its id, or at the end. */
function upsert<T extends { id: string }>(items: T[], item: T): T[] {
	return items.some(({ id }) => id === item.id)
		? items.map(other => (other.id === item.id ? item : other))
		: [...items, item];
}

function without<T extends { id: string }>(items: T[], removedId: string): T[] {
	return items.filter(({ id }) => id !== removedId);
}

export function createProjectsStore(): ProjectsStore {
	const projects = new FetchedOnce(projectCommands.projects);
	const projectStores = new Map<ProjectId, ProjectStore>();

	return {
		projects,
		project(projectId) {
			let project = projectStores.get(projectId);
			if (project === undefined) {
				project = createProjectStore(projectId, projects);
				projectStores.set(projectId, project);
			}
			return project;
		},
		async createProject(name) {
			const project = await projectCommands.createProject(name);
			projects.update(all => upsert(all, project));
			return project.id;
		},
		async joinProject(projectId) {
			const project = await projectCommands.joinProject(projectId);
			projects.update(all => upsert(all, project));
		},
		async leaveProject(projectId) {
			const left = await projectCommands.leaveProject(projectId);
			projects.update(all => without(all, left));
			projectStores.delete(left);
		},
	};
}

function createProjectStore(
	id: ProjectId,
	projects: FetchedOnce<ProjectSummary[]>,
): ProjectStore {
	const tasks = new FetchedOnce(() => projectCommands.tasks(id));
	return {
		id,
		tasks,
		async rename(name) {
			const project = await projectCommands.renameProject(id, name);
			projects.update(all => upsert(all, project));
		},
		async addTask(text) {
			const task = await projectCommands.addTask(id, text);
			tasks.update(all => upsert<Task>(all, task));
			return task.id;
		},
		async updateTask(taskId, text) {
			const task = await projectCommands.updateTask(id, taskId, text);
			tasks.update(all => upsert(all, task));
		},
		async deleteTask(taskId) {
			const deleted = await projectCommands.deleteTask(id, taskId);
			tasks.update(all => without(all, deleted));
		},
	};
}
