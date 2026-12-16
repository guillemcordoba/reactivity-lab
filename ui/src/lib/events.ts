import { type UnlistenFn, listen } from '@tauri-apps/api/event';

/** Sent under a handle's name instead of an event when the backend dropped
 * some of its events: whatever is held must be loaded again. */
export type Missed = { type: 'missed' };

/** Listens to one handle's events. Resolves once they reach `handler`. */
export function listenToHandle<Event>(
	handle: string,
	handler: (event: Event | Missed) => void,
): Promise<UnlistenFn> {
	return listen<Event | Missed>(handle, ({ payload }) => handler(payload));
}
