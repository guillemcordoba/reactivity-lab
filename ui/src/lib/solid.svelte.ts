import { type Accessor, createEffect, createRoot } from '@solidjs/signals';
import { createSubscriber } from 'svelte/reactivity';

/** A Solid accessor read from Svelte: while a Svelte effect reads
 * `current`, a Solid effect copies the accessor's value into `$state`.
 * Solid has no Svelte package, so this is the whole bridge. */
export function fromSolid<T>(read: Accessor<T>): { readonly current: T } {
	let current = $state.raw(read());
	const subscribe = createSubscriber(() =>
		createRoot(dispose => {
			createEffect(read, value => {
				current = value;
			});
			return dispose;
		}),
	);
	return {
		get current() {
			subscribe();
			return current;
		},
	};
}
