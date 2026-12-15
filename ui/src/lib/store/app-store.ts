import type {
	Profile,
	ProjectId,
	ProjectSummary,
	Task,
	TaskId,
} from '../types';

/** A value the backend owns, readable from any reactive context. `current`
 * is undefined until the first read resolves. */
export interface Query<T> {
	readonly current: T | undefined;
	readonly error: unknown;
}

/** What the components need. Each branch implements it with a different
 * reactivity pattern; the components and the e2e spec stay the same. */
export interface AppStore {
	/** `null` once loaded if no profile has been created yet. */
	myProfile(): Query<Profile | null>;
	/** The projects this node is in. */
	projects(): Query<ProjectSummary[]>;
	tasks(projectId: ProjectId): Query<Task[]>;

	setMyProfile(profile: Profile): Promise<void>;

	createProject(name: string): Promise<ProjectId>;
	joinProject(projectId: ProjectId): Promise<void>;
	leaveProject(projectId: ProjectId): Promise<void>;
	renameProject(projectId: ProjectId, name: string): Promise<void>;

	addTask(projectId: ProjectId, text: string): Promise<TaskId>;
	updateTask(projectId: ProjectId, taskId: TaskId, text: string): Promise<void>;
	deleteTask(projectId: ProjectId, taskId: TaskId): Promise<void>;
}
