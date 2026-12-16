/** A read fetched once, the first time something reads it, and never again:
 * the non-reactive baseline. Its store still writes into it what its own
 * commands return, so a write shows as soon as the command resolves. */
export class FetchedOnce<T> {
	#current = $state.raw<T>();
	#error = $state.raw<unknown>();
	#fetch: (() => Promise<T>) | undefined;
	/** Changes made before the fetch resolved, applied on top of what it
	 * returns: it may have read the backend before those writes. */
	#early: ((current: T) => T)[] = [];

	constructor(fetch: () => Promise<T>) {
		this.#fetch = fetch;
	}

	#start() {
		const fetch = this.#fetch;
		if (fetch === undefined) return;
		this.#fetch = undefined;
		fetch().then(
			value => (this.#current = this.#early.reduce((v, f) => f(v), value)),
			error => (this.#error = error),
		);
	}

	/** `undefined` until the fetch resolves. */
	get current() {
		this.#start();
		return this.#current;
	}

	get error() {
		this.#start();
		return this.#error;
	}

	/** Applies `change` to what is held, such as what a command returned.
	 * Changing it twice the same way must change nothing. */
	update(change: (current: T) => T) {
		if (this.#current === undefined) this.#early.push(change);
		else this.#current = change(this.#current);
	}
}
