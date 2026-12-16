import type { SyncConfig } from '@tanstack/svelte-db';

export type Change<T> =
	{ type: 'upsert'; value: T } | { type: 'delete'; key: string };

interface TauriCollectionOptions<T extends object, Event> {
	id: string;
	getKey: (item: T) => string;
	load: () => Promise<T[]>;
	listen: (on: (event: Event) => void) => Promise<() => void>;
	changeOf: (event: Event) => Change<T>;
}

type SyncParams<T extends object> = Parameters<
	SyncConfig<T, string>['sync']
>[0];

/** Options for a TanStack DB collection fed by a Tauri read and its
 * events. While the collection syncs, it listens to the events and, once
 * listening, loads: a load is a snapshot write, and each event after it
 * one sync write. `utils.apply` writes a change the same way, for what a
 * command returned. */
export function tauriCollectionOptions<T extends object, Event>(
	options: TauriCollectionOptions<T, Event>,
) {
	const { getKey } = options;
	let syncing: SyncParams<T> | undefined;
	let ready = false;
	// Rows keep the order they arrived in, as on the other branches: a
	// collection is otherwise ordered by key.
	const arrivals = new Map<string, number>();
	let nextArrival = 0;

	/** Nothing to write while the collection does not sync: its next sync
	 * loads everything. */
	function apply(change: Change<T>) {
		if (syncing === undefined) return;
		const { begin, write, commit, collection } = syncing;
		begin();
		if (change.type === 'delete') {
			if (collection.has(change.key))
				write({ type: 'delete', key: change.key });
		} else {
			const key = getKey(change.value);
			const exists = collection.has(key);
			if (!exists) arrivals.set(key, nextArrival++);
			write({ type: exists ? 'update' : 'insert', value: change.value });
		}
		commit();
	}

	const sync: SyncConfig<T, string>['sync'] = params => {
		syncing = params;
		let stopped = false;
		let loading: Promise<void> | undefined;
		let loadAgain = false;

		/** One load at a time: asked for during a load, it reads once more
		 * after it. */
		const load = (): Promise<void> => {
			if (loading) {
				loadAgain = true;
				return loading;
			}
			loading = (async () => {
				try {
					do {
						loadAgain = false;
						const rows = await options.load();
						if (stopped) return;
						params.begin({ snapshot: true });
						arrivals.clear();
						for (const row of rows) {
							arrivals.set(getKey(row), nextArrival++);
							params.write({ type: 'insert', value: row });
						}
						params.commit();
						if (!ready) params.markReady();
						ready = true;
					} while (loadAgain);
				} catch (error) {
					if (ready) params.reportError(error);
					else params.fail(error);
				} finally {
					loading = undefined;
				}
			})();
			return loading;
		};

		const listening = options.listen(event =>
			// An event before the first load finished: read again.
			ready ? apply(options.changeOf(event)) : load(),
		);
		listening.then(load);
		return () => {
			stopped = true;
			syncing = undefined;
			ready = false;
			listening.then(unlisten => unlisten());
		};
	};

	return {
		id: options.id,
		getKey,
		compare: (a: T, b: T) =>
			(arrivals.get(getKey(a)) ?? Number.MAX_SAFE_INTEGER) -
			(arrivals.get(getKey(b)) ?? Number.MAX_SAFE_INTEGER),
		sync: { sync },
		utils: { apply },
	};
}
