import type { SyncConfig } from '@tanstack/svelte-db';

import { projectCommands } from './commands';
import type { ProjectEvent, ProjectId, Task } from './types';

/** A task as held here: with the order it arrived in, which the queries
 * sort by. A live query is otherwise ordered by key, and task ids are
 * random. */
export type TaskRow = Task & { order: number };

type SyncParams = Parameters<SyncConfig<TaskRow, string>['sync']>[0];

/** Options for the one collection holding every task of every project this
 * node is in, keyed by task id. Its sync follows membership: it listens to
 * the projects handle and reads the projects, and for each joined project
 * listens to that project and loads its tasks. A project left is unlistened
 * and its tasks deleted. `utils` lets commands do the same at once. */
export function tasksCollectionOptions() {
	let syncing: SyncParams | undefined;
	const followed = new Map<ProjectId, Promise<() => void>>();
	// Rows keep the order they arrived in, as on the other branches.
	const arrivals = new Map<string, number>();
	let nextArrival = 0;

	function write(params: SyncParams, task: Task) {
		const exists = params.collection.has(task.id);
		const order = arrivals.get(task.id) ?? nextArrival++;
		arrivals.set(task.id, order);
		params.write({
			type: exists ? 'update' : 'insert',
			value: { ...task, order },
		});
	}

	function remove(params: SyncParams, taskId: string) {
		if (!params.collection.has(taskId)) return;
		arrivals.delete(taskId);
		params.write({ type: 'delete', key: taskId });
	}

	/** One event, or what a command returned as the event it will become. */
	function apply(event: ProjectEvent) {
		const params = syncing;
		if (params === undefined) return;
		params.begin();
		if (event.type === 'taskUpserted') write(params, event.task);
		else remove(params, event.taskId);
		params.commit();
	}

	/** Writes a project's tasks as loaded, and deletes its rows that are
	 * gone. */
	async function load(projectId: ProjectId) {
		const tasks = await projectCommands.tasks(projectId);
		const params = syncing;
		if (params === undefined || !followed.has(projectId)) return;
		const loaded = new Set(tasks.map(({ id }) => id));
		params.begin();
		for (const task of params.collection.toArray)
			if (task.projectId === projectId && !loaded.has(task.id))
				remove(params, task.id);
		for (const task of tasks) write(params, task);
		params.commit();
	}

	/** Listens to the project first, then loads its tasks. */
	function follow(projectId: ProjectId): Promise<void> {
		if (syncing === undefined || followed.has(projectId))
			return Promise.resolve();
		const listening = projectCommands.listenToProject(projectId, apply);
		followed.set(projectId, listening);
		return listening.then(() => load(projectId));
	}

	function unfollow(projectId: ProjectId) {
		const listening = followed.get(projectId);
		if (listening === undefined) return;
		followed.delete(projectId);
		listening.then(unlisten => unlisten());
		const params = syncing;
		if (params === undefined) return;
		params.begin();
		for (const task of params.collection.toArray)
			if (task.projectId === projectId) remove(params, task.id);
		params.commit();
	}

	const sync: SyncConfig<TaskRow, string>['sync'] = params => {
		syncing = params;
		const listening = projectCommands.listenToProjects(event => {
			if (event.type === 'projectUpserted') follow(event.project.id);
			else unfollow(event.projectId);
		});
		listening
			.then(() => projectCommands.projects())
			.then(projects => Promise.all(projects.map(({ id }) => follow(id))))
			.then(() => params.markReady(), params.fail);
		return () => {
			syncing = undefined;
			listening.then(unlisten => unlisten());
			for (const projectId of [...followed.keys()]) unfollow(projectId);
		};
	};

	return {
		id: 'tasks',
		getKey: (task: TaskRow) => task.id,
		sync: { sync },
		utils: { apply, follow, unfollow },
	};
}
