// Hand-written mirrors of the Rust types in crates/projects-node/src/profiles.rs
// and projects.rs.

declare const projectIdBrand: unique symbol;
declare const taskIdBrand: unique symbol;

export type ProjectId = string & { [projectIdBrand]: true };
export type TaskId = string & { [taskIdBrand]: true };

export interface Profile {
	name: string;
}

export interface ProjectSummary {
	id: ProjectId;
	name: string;
}

export interface Task {
	id: TaskId;
	projectId: ProjectId;
	text: string;
}

export type ProfileEvent = { type: 'profileSet'; profile: Profile };

export type ProjectsEvent =
	| { type: 'projectUpserted'; project: ProjectSummary }
	| { type: 'projectRemoved'; projectId: ProjectId };

export type ProjectEvent =
	| { type: 'taskUpserted'; task: Task }
	| { type: 'taskRemoved'; projectId: ProjectId; taskId: TaskId };
