import { createSubscriber } from 'svelte/reactivity';

interface LiveQueryOptions<T, Event> {
	load: () => Promise<T>;
	listen: (on: (event: Event) => void) => Promise<() => void>;
	/** A reducer: the value with one event applied. Omitted: every event
	 * loads again. */
	reduce?: (value: T, event: Event) => T;
}

/** A backend read that listens to its handle while something reads it:
 * on the first read it starts listening and, once listening, loads; it
 * stops listening when nothing reads it any more. */
export class LiveQuery<T, Event = unknown> {
	#value = $state<T>();
	#options: LiveQueryOptions<T, Event>;
	#loading: Promise<void> | undefined;
	#loadAgain = false;
	#subscribe = createSubscriber(() => {
		const listening = this.#options.listen(event => this.apply(event));
		listening.then(() => this.load());
		return () => listening.then(unlisten => unlisten());
	});

	constructor(options: LiveQueryOptions<T, Event>) {
		this.#options = options;
	}

	/** For `await` in templates: pending until the first load, then a new
	 * resolved promise each time the value changes. */
	get value(): Promise<T> {
		this.#subscribe();
		const value = this.#value;
		if (value !== undefined) return Promise.resolve(value);
		return this.load().then(() => this.#value as T);
	}

	/** `undefined` until loaded. For values derived from several reads,
	 * which must read each synchronously to be tracked. */
	get current(): T | undefined {
		this.#subscribe();
		return this.#value;
	}

	/** Sets the value to `change` applied to it, once loaded; before that,
	 * nothing: the load to come reads it whole. */
	update(change: (value: T) => T) {
		if (this.#value !== undefined) this.#value = change(this.#value);
	}

	/** Reduces an event into the value once loaded; before that, or without
	 * `reduce`, loads again. Applying the same event twice changes nothing. */
	apply(event: Event) {
		if (this.#value !== undefined && this.#options.reduce)
			this.#value = this.#options.reduce(this.#value, event);
		else this.load();
	}

	/** One load at a time: asked for during a load, it reads once more after
	 * it, so what it ends with is at least as new as the ask. */
	load(): Promise<void> {
		if (this.#loading) {
			this.#loadAgain = true;
			return this.#loading;
		}
		this.#loading = (async () => {
			try {
				do {
					this.#loadAgain = false;
					this.#value = await this.#options.load();
				} while (this.#loadAgain);
			} finally {
				this.#loading = undefined;
			}
		})();
		return this.#loading;
	}
}
