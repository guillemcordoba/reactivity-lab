import {
	type ReactivePromise,
	type RelayState,
	reactive,
	relay,
} from 'signalium';

interface LoadAndListenOptions<T, Event> {
	load: () => Promise<T>;
	listen: (on: (event: Event) => void) => Promise<() => void>;
	/** A reducer: the value with one event applied. Omitted: every event
	 * loads again. */
	reduce?: (value: T, event: Event) => T;
}

/** A read as a Signalium relay: while something watches it, it listens to
 * its handle and, once listening, loads; it stops listening when nothing
 * watches it any more. Calling it returns its `ReactivePromise`. */
export function loadAndListen<T, Event>(
	options: LoadAndListenOptions<T, Event>,
) {
	/** Present while watched. */
	let state: RelayState<T> | undefined;

	/** Loads again; the relay keeps the latest load's result. Nothing to do
	 * while unwatched: the next watch loads. */
	const reload = (): Promise<void> => {
		if (state === undefined) return Promise.resolve();
		const loading = options.load();
		state.setPromise(loading);
		return loading.then(() => {});
	};

	/** Sets the value to `change` applied to it, once loaded and while
	 * watched; otherwise nothing: the next load reads it whole. */
	const update = (change: (value: T) => T) => {
		if (state?.value !== undefined) state.value = change(state.value);
	};

	/** Reduces an event into the value once loaded; before that, or without
	 * `reduce`, loads again. */
	const apply = (event: Event) => {
		if (state?.value !== undefined && options.reduce)
			state.value = options.reduce(state.value, event);
		else reload();
	};

	const read = reactive(() =>
		relay<T>(relayState => {
			state = relayState;
			const listening = options.listen(apply);
			// Listening first, then loading: no event falls in between.
			listening.then(reload);
			return () => {
				state = undefined;
				listening.then(unlisten => unlisten());
			};
		}),
	);
	return Object.assign(read as () => ReactivePromise<T>, {
		apply,
		reload,
		update,
	});
}
