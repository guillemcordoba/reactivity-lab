import type { QueryClient } from '@tanstack/svelte-query';

import { readAgain } from '$lib/read-again';

import { profileCommands } from './commands';
import { profileKeys } from './queries';

let markListening: () => void;
/** Resolves once the profile's events reach the cache. */
export const profileEventsListening = new Promise<void>(
	resolve => (markListening = resolve),
);

/** Wired once, from the app's layout: any event of the profiles handle
 * invalidates the profile. Returns the unlisten. */
export function listenToProfileEvents(client: QueryClient) {
	const listening = profileCommands.listenToProfiles(() =>
		readAgain(client, profileKeys.mine()),
	);
	listening.then(() => markListening());
	return () => listening.then(unlisten => unlisten());
}
