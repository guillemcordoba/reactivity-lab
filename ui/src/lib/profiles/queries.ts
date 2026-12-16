import { queryOptions } from '@tanstack/svelte-query';

import { profileCommands } from './commands';
import { profileEventsListening } from './events';

export const profileKeys = {
	all: ['profiles'] as const,
	mine: () => [...profileKeys.all, 'mine'] as const,
};

/** `null` if no profile has been created yet. */
export const myProfileQuery = () =>
	queryOptions({
		queryKey: profileKeys.mine(),
		// Reads only once events reach the cache, so none falls in between.
		queryFn: async () => {
			await profileEventsListening;
			return profileCommands.myProfile();
		},
	});
