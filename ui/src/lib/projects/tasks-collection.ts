import type { SyncConfig } from '@tanstack/svelte-db';

import { projectCommands } from './commands';
import type { ProjectId, Task, TaskId } from './types';

/** A task as held here: with the order it arrived in, which the queries
 * sort by. A live query is otherwise ordered by key, and task ids are
 * random. */
export type TaskRow = Task & { order: number };

type SyncParams = Parameters<SyncConfig<TaskRow, string>['sync']>[0];

/** Options for the one collection holding every task of every project this
 * node is in, keyed by task id. Its sync follows membership: it listens to
 * the projects handle and reads the projects, and for each joined project
 * listens to that project and then loads its tasks once. After that, an
 * event only says which task changed, and that one task is read again: the
 * frontend never interprets a change. `utils` lets commands do the same. */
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

	/** Reads one task again: writes it as it is now, or deletes it if it is
	 * gone. */
	async function reread(projectId: ProjectId, taskId: TaskId) {
		const task = await projectCommands.task(projectId, taskId);
		const params = syncing;
		if (params === undefined || !followed.has(projectId)) return;
		params.begin();
		if (task) write(params, task);
		else remove(params, taskId);
		params.commit();
	}

	/** Listens to the project first, then loads all its tasks once. */
	async function follow(projectId: ProjectId) {
		if (syncing === undefined || followed.has(projectId)) return;
		const listening = projectCommands.listenToProject(projectId, ({ taskId }) =>
			reread(projectId, taskId),
		);
		followed.set(projectId, listening);
		await listening;
		const tasks = await projectCommands.tasks(projectId);
		const params = syncing;
		if (params === undefined || !followed.has(projectId)) return;
		params.begin();
		for (const task of tasks) write(params, task);
		params.commit();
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
		utils: { reread, follow, unfollow },
	};
}
