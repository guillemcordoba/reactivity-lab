// Hand-written mirrors of the Rust types in crates/projects-node/src/projects.

declare const projectIdBrand: unique symbol;
declare const taskIdBrand: unique symbol;

export type ProjectId = string & { [projectIdBrand]: true };
export type TaskId = string & { [taskIdBrand]: true };

export interface ProjectSummary {
	id: ProjectId;
	name: string;
}

export interface Task {
	id: TaskId;
	projectId: ProjectId;
	text: string;
}

export type ProjectsEvent =
	| { type: 'projectUpserted'; project: ProjectSummary }
	| { type: 'projectRemoved'; projectId: ProjectId };

export type ProjectEvent =
	| { type: 'taskUpserted'; task: Task }
	| { type: 'taskRemoved'; projectId: ProjectId; taskId: TaskId };

/** A project's Tauri event on this branch: only which task changed, whether
 * it was added, changed or removed. */
export type TaskChanged = { taskId: TaskId };
