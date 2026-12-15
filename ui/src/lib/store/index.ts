import { createFetchOnceStore } from './fetch-once-store.svelte';

export type { Query, TodoStore } from './todo-store';

/** The one line each branch changes: which pattern backs the app. */
export const todoStore = createFetchOnceStore();
