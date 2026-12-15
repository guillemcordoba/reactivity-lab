import { client } from '../client';
import type { AppStore, Query } from './app-store';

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

export function createFetchOnceStore(): AppStore {
	return {
		myProfile: () => fetchOnce(client.myProfile),
		projects: () => fetchOnce(client.projects),
		tasks: projectId => fetchOnce(() => client.tasks(projectId)),
		setMyProfile: client.setMyProfile,
		createProject: client.createProject,
		joinProject: client.joinProject,
		leaveProject: client.leaveProject,
		renameProject: client.renameProject,
		addTask: client.addTask,
		updateTask: client.updateTask,
		deleteTask: client.deleteTask,
	};
}
