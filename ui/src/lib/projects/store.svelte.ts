import {
	count,
	createCollection,
	createLiveQueryCollection,
	eq,
} from '@tanstack/svelte-db';
import { createContext } from 'svelte';

import { tauriCollectionOptions } from '$lib/tauri-collection';

import { projectCommands } from './commands';
import { tasksCollectionOptions } from './tasks-collection';
import type { ProjectId, ProjectSummary, ProjectsEvent, TaskId } from './types';

/** The projects this node is in. Mirrors the node's project methods. Holds
 * one collection per entity type: every list and count is a query over
 * them. */
export class ProjectsStore {
	/** Every project this node is in, by id. */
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
	/** Every task of every project this node is in, by id. */
	readonly tasks = createCollection(tasksCollectionOptions());
	/** One row per project with tasks: its id and how many it has. */
	readonly taskCounts = createLiveQueryCollection(q =>
		q
			.from({ task: this.tasks })
			.groupBy(({ task }) => task.projectId)
			.select(({ task }) => ({
				projectId: task.projectId,
				count: count(task.id),
			})),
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

	async createProject(name: string): Promise<ProjectId> {
		const project = await projectCommands.createProject(name);
		this.projects.utils.apply({ type: 'upsert', value: project });
		await this.tasks.utils.follow(project.id);
		return project.id;
	}

	async joinProject(projectId: ProjectId) {
		const project = await projectCommands.joinProject(projectId);
		this.projects.utils.apply({ type: 'upsert', value: project });
		await this.tasks.utils.follow(project.id);
	}

	async leaveProject(projectId: ProjectId) {
		const left = await projectCommands.leaveProject(projectId);
		this.projects.utils.apply({ type: 'delete', key: left });
		this.tasks.utils.unfollow(left);
		this.#stores.delete(left);
	}
}

/** One project this node is in. Mirrors `ProjectHandle`: its queries over
 * the shared collections, and its commands. */
export class ProjectStore {
	readonly id: ProjectId;
	/** This project's tasks: a query, not a collection of its own. */
	readonly tasks;
	/** One row with the count, or none while the project has no tasks. */
	readonly taskCount;
	#projects: ProjectsStore;

	constructor(id: ProjectId, projects: ProjectsStore) {
		this.id = id;
		this.#projects = projects;
		this.tasks = createLiveQueryCollection(q =>
			q
				.from({ task: projects.tasks })
				.where(({ task }) => eq(task.projectId, id))
				.orderBy(({ task }) => task.order),
		);
		this.taskCount = createLiveQueryCollection(q =>
			q
				.from({ counts: projects.taskCounts })
				.where(({ counts }) => eq(counts.projectId, id)),
		);
	}

	async rename(name: string) {
		const project = await projectCommands.renameProject(this.id, name);
		this.#projects.projects.utils.apply({ type: 'upsert', value: project });
	}

	// Each write reads back the one task it touched, the same way an event
	// does: one path for every change, so a write never interprets what it
	// changed either.
	async addTask(text: string): Promise<TaskId> {
		const task = await projectCommands.addTask(this.id, text);
		await this.#projects.tasks.utils.reread(this.id, task.id);
		return task.id;
	}

	async updateTask(taskId: TaskId, text: string) {
		await projectCommands.updateTask(this.id, taskId, text);
		await this.#projects.tasks.utils.reread(this.id, taskId);
	}

	async deleteTask(taskId: TaskId) {
		await projectCommands.deleteTask(this.id, taskId);
		await this.#projects.tasks.utils.reread(this.id, taskId);
	}
}

export const [getProjectsStore, setProjectsStore] =
	createContext<ProjectsStore>();
