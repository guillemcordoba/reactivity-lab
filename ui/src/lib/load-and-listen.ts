import { readable } from 'svelte/store';

interface LoadAndListenOptions<T, Event> {
	load: () => Promise<T>;
	listen: (on: (event: Event) => void) => Promise<() => void>;
	/** A reducer: the value with one event applied. Omitted: every event
	 * loads again. */
	reduce?: (value: T, event: Event) => T;
}

/** A read as a Svelte `readable` store: with its first subscriber it
 * listens to its handle and, once listening, loads; with its last it stops
 * listening. `undefined` until loaded. */
export function loadAndListen<T, Event>(
	options: LoadAndListenOptions<T, Event>,
) {
	/** Present while subscribed. */
	let set: ((value: T | undefined) => void) | undefined;
	let value: T | undefined;
	let loading: Promise<void> | undefined;
	let loadAgain = false;

	/** One load at a time: asked for during a load, it reads once more after
	 * it. Nothing to do while unsubscribed: the next subscriber loads. */
	const reload = (): Promise<void> => {
		if (set === undefined) return Promise.resolve();
		if (loading) {
			loadAgain = true;
			return loading;
		}
		loading = (async () => {
			try {
				do {
					loadAgain = false;
					const loaded = await options.load();
					set?.((value = loaded));
				} while (loadAgain && set);
			} finally {
				loading = undefined;
			}
		})();
		return loading;
	};

	/** Sets the value to `change` applied to it, once loaded and while
	 * subscribed; otherwise nothing: the next load reads it whole. */
	const update = (change: (value: T) => T) => {
		if (value !== undefined && set) set((value = change(value)));
	};

	/** Reduces an event into the value once loaded; before that, or without
	 * `reduce`, loads again. */
	const apply = (event: Event) => {
		if (value !== undefined && options.reduce && set)
			set((value = options.reduce(value, event)));
		else reload();
	};

	const store = readable<T | undefined>(undefined, setValue => {
		set = setValue;
		const listening = options.listen(apply);
		// Listening first, then loading: no event falls in between.
		listening.then(reload);
		return () => {
			set = undefined;
			value = undefined;
			listening.then(unlisten => unlisten());
		};
	});
	return Object.assign(store, { apply, reload, update });
}
