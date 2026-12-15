import type { Profile, Todo, TodoId } from '../types';

/** A value the backend owns, readable from any reactive context. `current`
 * is undefined until the first read resolves. */
export interface Query<T> {
	readonly current: T | undefined;
	readonly error: unknown;
}

/** What the components need. Each branch implements it with a different
 * reactivity pattern; the components and the e2e spec stay the same. */
export interface TodoStore {
	/** `null` once loaded if no profile has been created yet. */
	myProfile(): Query<Profile | null>;
	todos(): Query<Todo[]>;

	setMyProfile(profile: Profile): Promise<void>;
	addTodo(text: string): Promise<TodoId>;
	updateTodo(todoId: TodoId, text: string): Promise<void>;
	deleteTodo(todoId: TodoId): Promise<void>;
}
