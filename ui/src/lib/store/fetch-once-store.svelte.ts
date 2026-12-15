import { client } from '../client';
import type { Query, TodoStore } from './todo-store';

/** The non-reactive baseline: each read fetches once and never updates. The
 * e2e spec fails on it as soon as a change has to show up by itself. */
function fetchOnce<T>(fetch: () => Promise<T>): Query<T> {
	const query = $state<{ current: T | undefined; error: unknown }>({
		current: undefined,
		error: undefined,
	});
	fetch().then(
		value => (query.current = value),
		error => (query.error = error),
	);
	return query;
}

export function createFetchOnceStore(): TodoStore {
	return {
		myProfile: () => fetchOnce(client.myProfile),
		todos: () => fetchOnce(client.todos),
		setMyProfile: client.setMyProfile,
		addTodo: client.addTodo,
		updateTodo: client.updateTodo,
		deleteTodo: client.deleteTodo,
	};
}
