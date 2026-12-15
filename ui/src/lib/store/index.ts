import { createFetchOnceStore } from './fetch-once-store.svelte';

export type { AppStore, Query } from './app-store';

/** The one line each branch changes: which pattern backs the app. */
export const appStore = createFetchOnceStore();
