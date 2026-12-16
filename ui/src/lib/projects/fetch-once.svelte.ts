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
	const projectStores = new Map<
		ProjectId,
		{ store: ProjectStore; destroy: () => void }
	>();

	function project(projectId: ProjectId) {
		let entry = projectStores.get(projectId);
		if (entry === undefined) {
			// A `$derived` stops updating once the effect it was created in is
			// destroyed, and this is first called from whatever template or
			// derived reads it. A root of its own keeps the store's deriveds
			// alive until this node leaves the project.
			let store!: ProjectStore;
			const destroy = $effect.root(() => {
				store = createProjectStore(projectId, projects);
			});
			entry = { store, destroy };
			projectStores.set(projectId, entry);
		}
		return entry.store;
	}

	const totalTasks = $derived.by(() => {
		const counts = projects.current?.map(({ id }) => project(id).taskCount);
		if (counts === undefined || counts.includes(undefined)) return undefined;
		return counts.reduce<number>((total, count) => total + count!, 0);
	});

	return {
		projects,
		get totalTasks() {
			return totalTasks;
		},
		project,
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
			projectStores.get(left)?.destroy();
			projectStores.delete(left);
		},
	};
}

function createProjectStore(
	id: ProjectId,
	projects: FetchedOnce<ProjectSummary[]>,
): ProjectStore {
	const tasks = new FetchedOnce(() => projectCommands.tasks(id));
	const taskCount = $derived(tasks.current?.length);
	return {
		id,
		tasks,
		get taskCount() {
			return taskCount;
		},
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
