import type { QueryClient } from '@tanstack/svelte-query';

import { profileCommands } from './commands';
import { applyProfileEvent } from './events';
import type { Profile } from './types';

/** Sets what the command returned into the cache before resolving, so it
 * shows the write. */
export async function setMyProfile(client: QueryClient, profile: Profile) {
	const written = await profileCommands.setMyProfile(profile);
	applyProfileEvent(client, { type: 'profileSet', profile: written });
}
