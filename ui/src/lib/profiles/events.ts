import type { QueryClient } from '@tanstack/svelte-query';

import { readAgain } from '$lib/read-again';

import { profileCommands } from './commands';
import { profileKeys } from './queries';
import type { ProfileEvent } from './types';

let markListening: () => void;
/** Resolves once the profile's events reach the cache. */
export const profileEventsListening = new Promise<void>(
	resolve => (markListening = resolve),
);

/** Sets the profile an event carries into the cache; with nothing cached
 * yet (an event before the first load), invalidates it instead. */
export function applyProfileEvent(client: QueryClient, event: ProfileEvent) {
	if (client.getQueryData(profileKeys.mine()) === undefined)
		readAgain(client, profileKeys.mine());
	else client.setQueryData(profileKeys.mine(), event.profile);
}

/** Wired once, from the app's layout. Returns the unlisten. */
export function listenToProfileEvents(client: QueryClient) {
	const listening = profileCommands.listenToProfiles(event =>
		applyProfileEvent(client, event),
	);
	listening.then(() => markListening());
	return () => listening.then(unlisten => unlisten());
}
