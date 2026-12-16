import { createContext } from 'svelte';

import { projectCommands } from './commands';
import type { ProjectId, ProjectSummary, Task, TaskId } from './types';

/** The projects this node is in. Mirrors the node's project methods.
 * Listens for as long as the app lives, and loads again on any event. */
export class ProjectsStore {
	/** `undefined` until loaded. */
	projects = $state<ProjectSummary[]>();
	#stores = new Map<ProjectId, ProjectStore>();
	#loading: Promise<void> | undefined;
	#loadAgain = false;

	constructor() {
		projectCommands.listenToProjects(() => this.load()).then(() => this.load());
	}

	/** One load at a time: asked for during a load, it reads once more after
	 * it, so what it ends with is at least as new as the ask. */
	load(): Promise<void> {
		if (this.#loading) {
			this.#loadAgain = true;
			return this.#loading;
		}
		this.#loading = (async () => {
			try {
				do {
					this.#loadAgain = false;
					this.#keep(await projectCommands.projects());
				} while (this.#loadAgain);
			} finally {
				this.#loading = undefined;
			}
		})();
		return this.#loading;
	}

	/** Gives each listed project its store here, outside any template: a
	 * `$state` created while a template or derived runs is not tracked by
	 * it, so a list row that created its project's store would never see its
	 * tasks load. Projects no longer listed were left: their stores go. */
	#keep(projects: ProjectSummary[]) {
		this.projects = projects;
		for (const { id } of projects) this.project(id);
		for (const [id, store] of this.#stores) {
			if (projects.some(project => project.id === id)) continue;
			store.stopListening();
			this.#stores.delete(id);
		}
	}

	/** Tasks across every project this node is in, `undefined` until each
	 * project's tasks are loaded. */
	get totalTasks() {
		const counts = this.projects?.map(({ id }) => this.project(id).taskCount);
		if (counts === undefined || counts.includes(undefined)) return undefined;
		return counts.reduce<number>((total, count) => total + count!, 0);
	}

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
		await this.load();
		return project.id;
	}

	async joinProject(projectId: ProjectId) {
		await projectCommands.joinProject(projectId);
		await this.load();
	}

	async leaveProject(projectId: ProjectId) {
		await projectCommands.leaveProject(projectId);
		await this.load();
	}
}

/** One project this node is in. Mirrors `ProjectHandle`. Listens until
 * this node leaves the project, and loads again on any of its events. */
export class ProjectStore {
	/** `undefined` until loaded. */
	tasks = $state<Task[]>();
	readonly id: ProjectId;
	#projects: ProjectsStore;
	#listening: Promise<() => void>;
	#loading: Promise<void> | undefined;
	#loadAgain = false;

	constructor(id: ProjectId, projects: ProjectsStore) {
		this.id = id;
		this.#projects = projects;
		this.#listening = projectCommands.listenToProject(id, () => this.load());
		this.#listening.then(() => this.load());
	}

	/** One load at a time: asked for during a load, it reads once more after
	 * it, so what it ends with is at least as new as the ask. */
	load(): Promise<void> {
		if (this.#loading) {
			this.#loadAgain = true;
			return this.#loading;
		}
		this.#loading = (async () => {
			try {
				do {
					this.#loadAgain = false;
					this.tasks = await projectCommands.tasks(this.id);
				} while (this.#loadAgain);
			} finally {
				this.#loading = undefined;
			}
		})();
		return this.#loading;
	}

	/** `undefined` until the tasks are loaded. */
	get taskCount() {
		return this.tasks?.length;
	}

	async rename(name: string) {
		await projectCommands.renameProject(this.id, name);
		await this.#projects.load();
	}

	async addTask(text: string): Promise<TaskId> {
		const task = await projectCommands.addTask(this.id, text);
		await this.load();
		return task.id;
	}

	async updateTask(taskId: TaskId, text: string) {
		await projectCommands.updateTask(this.id, taskId, text);
		await this.load();
	}

	async deleteTask(taskId: TaskId) {
		await projectCommands.deleteTask(this.id, taskId);
		await this.load();
	}

	stopListening() {
		this.#listening.then(unlisten => unlisten());
	}
}

export const [getProjectsStore, setProjectsStore] =
	createContext<ProjectsStore>();
