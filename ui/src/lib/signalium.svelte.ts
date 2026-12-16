import { watcher } from 'signalium';
import { createSubscriber } from 'svelte/reactivity';

/** A Signalium read from Svelte: a watcher keeps it active and says when it
 * changed, and `createSubscriber` turns that into a value Svelte tracks,
 * watched only while a Svelte effect reads `current`. Signalium has no
 * Svelte package, so this is the whole bridge. */
export function fromSignalium<T>(read: () => T): { readonly current: T } {
	const watched = watcher(read);
	const subscribe = createSubscriber(update => watched.addListener(update));
	return {
		get current() {
			subscribe();
			return watched.value as T;
		},
	};
}
