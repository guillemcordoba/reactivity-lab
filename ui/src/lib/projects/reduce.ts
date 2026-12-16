import type {
	ProjectEvent,
	ProjectSummary,
	ProjectsEvent,
	Task,
} from './types';

/** Puts `item` in place of the one with its id, or at the end. */
function upsert<T extends { id: string }>(items: T[], item: T): T[] {
	return items.some(({ id }) => id === item.id)
		? items.map(other => (other.id === item.id ? item : other))
		: [...items, item];
}

function without<T extends { id: string }>(items: T[], removedId: string): T[] {
	return items.filter(({ id }) => id !== removedId);
}

/** Applying the same event twice changes nothing. */
export function reduceProjects(
	projects: ProjectSummary[],
	event: ProjectsEvent,
): ProjectSummary[] {
	return event.type === 'projectUpserted'
		? upsert(projects, event.project)
		: without(projects, event.projectId);
}

/** Applying the same event twice changes nothing. */
export function reduceTasks(tasks: Task[], event: ProjectEvent): Task[] {
	return event.type === 'taskUpserted'
		? upsert(tasks, event.task)
		: without(tasks, event.taskId);
}
