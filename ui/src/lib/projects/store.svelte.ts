import {
	type Accessor,
	type Owner,
	type Setter,
	createMemo,
	createRoot,
	createSignal,
	flush,
	getOwner,
	runWithOwner,
} from '@solidjs/signals';
import { createContext } from 'svelte';

import { projectCommands } from './commands';
import { reduceProjects, reduceTasks } from './reduce';
import type {
	ProjectEvent,
	ProjectId,
	ProjectSummary,
	ProjectsEvent,
	Task,
	TaskId,
} from './types';

/** The projects this node is in. Mirrors the node's project methods.
 * Listens for as long as the app lives, and reduces each event into its
 * signal. */
export class ProjectsStore {
	/** `undefined` until loaded. */
	readonly projects: Accessor<ProjectSummary[] | undefined>;
	/** Tasks across every project this node is in, `undefined` until each
	 * project's tasks are loaded. */
	readonly totalTasks: Accessor<number | undefined>;
	#setProjects: Setter<ProjectSummary[] | undefined>;
	/** Owns every memo of these stores, for as long as the app lives. */
	#owner: Owner;
	#stores = new Map<ProjectId, ProjectStore>();
	#loading: Promise<void> | undefined;
	#loadAgain = false;

	constructor() {
		[this.projects, this.#setProjects] = createSignal<ProjectSummary[]>();
		this.#owner = createRoot(() => getOwner()!);
		this.totalTasks = runWithOwner(this.#owner, () =>
			createMemo(() => {
				const counts = this.projects()?.map(({ id }) =>
					this.project(id).taskCount(),
				);
				if (counts === undefined || counts.includes(undefined))
					return undefined;
				return counts.reduce<number>((total, count) => total + count!, 0);
			}),
		);
		projectCommands
			.listenToProjects(event => {
				if (this.projects() !== undefined) this.reduce(event);
				// An event before the first load finished: read again.
				else this.load();
			})
			.then(() => this.load());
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
					this.#setProjects(await projectCommands.projects());
					flush();
				} while (this.#loadAgain);
			} finally {
				this.#loading = undefined;
			}
		})();
		return this.#loading;
	}

	/** The same store for the same id, until this node leaves the project.
	 * Created under the stores' own owner: a memo created inside another
	 * computation, such as `totalTasks`, is disposed when that one re-runs. */
	project(projectId: ProjectId): ProjectStore {
		let store = this.#stores.get(projectId);
		if (store === undefined) {
			store = runWithOwner(
				this.#owner,
				() => new ProjectStore(projectId, this),
			);
			this.#stores.set(projectId, store);
		}
		return store;
	}

	reduce(event: ProjectsEvent) {
		this.#setProjects(projects => reduceProjects(projects ?? [], event));
		if (event.type === 'projectRemoved') {
			this.#stores.get(event.projectId)?.stopListening();
			this.#stores.delete(event.projectId);
		}
		flush();
	}

	async createProject(name: string): Promise<ProjectId> {
		const project = await projectCommands.createProject(name);
		this.reduce({ type: 'projectUpserted', project });
		return project.id;
	}

	async joinProject(projectId: ProjectId) {
		const project = await projectCommands.joinProject(projectId);
		this.reduce({ type: 'projectUpserted', project });
	}

	async leaveProject(projectId: ProjectId) {
		const left = await projectCommands.leaveProject(projectId);
		this.reduce({ type: 'projectRemoved', projectId: left });
	}
}

/** One project this node is in. Mirrors `ProjectHandle`. Listens until
 * this node leaves the project, and reduces each event into its signal. */
export class ProjectStore {
	/** `undefined` until loaded. */
	readonly tasks: Accessor<Task[] | undefined>;
	/** `undefined` until the tasks are loaded. */
	readonly taskCount: Accessor<number | undefined>;
	readonly id: ProjectId;
	#setTasks: Setter<Task[] | undefined>;
	#projects: ProjectsStore;
	#listening: Promise<() => void>;
	#loading: Promise<void> | undefined;
	#loadAgain = false;

	constructor(id: ProjectId, projects: ProjectsStore) {
		this.id = id;
		this.#projects = projects;
		[this.tasks, this.#setTasks] = createSignal<Task[]>();
		this.taskCount = createMemo(() => this.tasks()?.length);
		this.#listening = projectCommands.listenToProject(id, event => {
			if (this.tasks() !== undefined) this.#reduce(event);
			// An event before the first load finished: read again.
			else this.load();
		});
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
					this.#setTasks(await projectCommands.tasks(this.id));
					flush();
				} while (this.#loadAgain);
			} finally {
				this.#loading = undefined;
			}
		})();
		return this.#loading;
	}

	/** Solid applies writes on its next flush: this one is applied before
	 * returning, so a write resolves with it in place. */
	#reduce(event: ProjectEvent) {
		this.#setTasks(tasks => reduceTasks(tasks ?? [], event));
		flush();
	}

	async rename(name: string) {
		const project = await projectCommands.renameProject(this.id, name);
		this.#projects.reduce({ type: 'projectUpserted', project });
	}

	async addTask(text: string): Promise<TaskId> {
		const task = await projectCommands.addTask(this.id, text);
		this.#reduce({ type: 'taskUpserted', task });
		return task.id;
	}

	async updateTask(taskId: TaskId, text: string) {
		const task = await projectCommands.updateTask(this.id, taskId, text);
		this.#reduce({ type: 'taskUpserted', task });
	}

	async deleteTask(taskId: TaskId) {
		const deleted = await projectCommands.deleteTask(this.id, taskId);
		this.#reduce({ type: 'taskRemoved', projectId: this.id, taskId: deleted });
	}

	stopListening() {
		this.#listening.then(unlisten => unlisten());
	}
}

export const [getProjectsStore, setProjectsStore] =
	createContext<ProjectsStore>();
