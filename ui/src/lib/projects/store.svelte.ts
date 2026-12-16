import {
	type InitialQueryBuilder,
	count,
	createCollection,
	createLiveQueryCollection,
} from '@tanstack/svelte-db';
import { createContext } from 'svelte';

import { tauriCollectionOptions } from '$lib/tauri-collection';

import { projectCommands } from './commands';
import type {
	ProjectEvent,
	ProjectId,
	ProjectSummary,
	ProjectsEvent,
	Task,
	TaskId,
} from './types';

/** The projects this node is in. Mirrors the node's project methods. */
export class ProjectsStore {
	readonly projects = createCollection(
		tauriCollectionOptions<ProjectSummary, ProjectsEvent>({
			id: 'projects',
			getKey: project => project.id,
			load: projectCommands.projects,
			listen: projectCommands.listenToProjects,
			changeOf: event =>
				event.type === 'projectUpserted'
					? { type: 'upsert', value: event.project }
					: { type: 'delete', key: event.projectId },
		}),
	);
	#stores = new Map<ProjectId, ProjectStore>();

	/** The same store for the same id, until this node leaves the project. */
	project(projectId: ProjectId): ProjectStore {
		let store = this.#stores.get(projectId);
		if (store === undefined) {
			store = new ProjectStore(projectId, this);
			this.#stores.set(projectId, store);
		}
		return store;
	}

	/** Every task across the projects listed now, for counting: a union of
	 * each project's tasks collection. The set of collections changes with
	 * the list, so a component runs this again whenever the list changes. */
	allTasks(q: InitialQueryBuilder, projectIds: ProjectId[]) {
		const sources = Object.fromEntries(
			projectIds.map((id, index) => [
				`project${index}`,
				this.project(id).tasks,
			]),
		);
		return q.unionAll(sources);
	}

	async createProject(name: string): Promise<ProjectId> {
		const project = await projectCommands.createProject(name);
		this.projects.utils.apply({ type: 'upsert', value: project });
		return project.id;
	}

	async joinProject(projectId: ProjectId) {
		const project = await projectCommands.joinProject(projectId);
		this.projects.utils.apply({ type: 'upsert', value: project });
	}

	async leaveProject(projectId: ProjectId) {
		const left = await projectCommands.leaveProject(projectId);
		this.projects.utils.apply({ type: 'delete', key: left });
		this.#stores.delete(left);
	}
}

/** One project this node is in. Mirrors `ProjectHandle`. */
export class ProjectStore {
	readonly id: ProjectId;
	readonly tasks;
	/** A live query with one row holding the count, or none while there are
	 * no tasks: aggregates need a `groupBy`. */
	readonly taskCount;
	#projects: ProjectsStore;

	constructor(id: ProjectId, projects: ProjectsStore) {
		this.id = id;
		this.#projects = projects;
		this.tasks = createCollection(
			tauriCollectionOptions<Task, ProjectEvent>({
				id: `tasks:${id}`,
				getKey: task => task.id,
				load: () => projectCommands.tasks(id),
				listen: on => projectCommands.listenToProject(id, on),
				changeOf: event =>
					event.type === 'taskUpserted'
						? { type: 'upsert', value: event.task }
						: { type: 'delete', key: event.taskId },
			}),
		);
		this.taskCount = createLiveQueryCollection(q =>
			q
				.from({ task: this.tasks })
				.groupBy(({ task }) => task.projectId)
				.select(({ task }) => ({ count: count(task.id) })),
		);
	}

	async rename(name: string) {
		const project = await projectCommands.renameProject(this.id, name);
		this.#projects.projects.utils.apply({ type: 'upsert', value: project });
	}

	async addTask(text: string): Promise<TaskId> {
		const task = await projectCommands.addTask(this.id, text);
		this.tasks.utils.apply({ type: 'upsert', value: task });
		return task.id;
	}

	async updateTask(taskId: TaskId, text: string) {
		const task = await projectCommands.updateTask(this.id, taskId, text);
		this.tasks.utils.apply({ type: 'upsert', value: task });
	}

	async deleteTask(taskId: TaskId) {
		const deleted = await projectCommands.deleteTask(this.id, taskId);
		this.tasks.utils.apply({ type: 'delete', key: deleted });
	}
}

export const [getProjectsStore, setProjectsStore] =
	createContext<ProjectsStore>();
