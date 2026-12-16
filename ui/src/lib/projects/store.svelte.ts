import { createContext } from 'svelte';

import { projectCommands } from './commands';
import { reduceProjects, reduceTasks } from './reduce';
import type {
	ProjectId,
	ProjectSummary,
	ProjectsEvent,
	Task,
	TaskId,
} from './types';

/** The projects this node is in. Mirrors the node's project methods.
 * Fetched once, when created: only its own writes reach it. */
export class ProjectsStore {
	/** `undefined` until loaded. */
	projects = $state<ProjectSummary[]>();
	#stores = new Map<ProjectId, ProjectStore>();

	constructor() {
		this.load();
	}

	async load() {
		this.projects = await projectCommands.projects();
		this.#storeEach(this.projects);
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

	/** Gives each project its store here, outside any template: a `$state`
	 * created while a template or derived runs is not tracked by it, so a
	 * list row that created its project's store would never see its tasks
	 * load. */
	#storeEach(projects: ProjectSummary[]) {
		for (const { id } of projects) this.project(id);
	}

	patch(event: ProjectsEvent) {
		this.projects = reduceProjects(this.projects ?? [], event);
		this.#storeEach(this.projects);
	}

	async createProject(name: string): Promise<ProjectId> {
		const project = await projectCommands.createProject(name);
		this.patch({ type: 'projectUpserted', project });
		return project.id;
	}

	async joinProject(projectId: ProjectId) {
		const project = await projectCommands.joinProject(projectId);
		this.patch({ type: 'projectUpserted', project });
	}

	async leaveProject(projectId: ProjectId) {
		const left = await projectCommands.leaveProject(projectId);
		this.patch({ type: 'projectRemoved', projectId: left });
		this.#stores.delete(left);
	}
}

/** One project this node is in. Mirrors `ProjectHandle`. Fetched once,
 * when created: only its own writes reach it. */
export class ProjectStore {
	/** `undefined` until loaded. */
	tasks = $state<Task[]>();
	readonly id: ProjectId;
	#projects: ProjectsStore;

	constructor(id: ProjectId, projects: ProjectsStore) {
		this.id = id;
		this.#projects = projects;
		this.load();
	}

	async load() {
		this.tasks = await projectCommands.tasks(this.id);
	}

	/** `undefined` until the tasks are loaded. */
	get taskCount() {
		return this.tasks?.length;
	}

	async rename(name: string) {
		const project = await projectCommands.renameProject(this.id, name);
		this.#projects.patch({ type: 'projectUpserted', project });
	}

	async addTask(text: string): Promise<TaskId> {
		const task = await projectCommands.addTask(this.id, text);
		this.tasks = reduceTasks(this.tasks ?? [], { type: 'taskUpserted', task });
		return task.id;
	}

	async updateTask(taskId: TaskId, text: string) {
		const task = await projectCommands.updateTask(this.id, taskId, text);
		this.tasks = reduceTasks(this.tasks ?? [], { type: 'taskUpserted', task });
	}

	async deleteTask(taskId: TaskId) {
		const deleted = await projectCommands.deleteTask(this.id, taskId);
		this.tasks = reduceTasks(this.tasks ?? [], {
			type: 'taskRemoved',
			projectId: this.id,
			taskId: deleted,
		});
	}
}

export const [getProjectsStore, setProjectsStore] =
	createContext<ProjectsStore>();
