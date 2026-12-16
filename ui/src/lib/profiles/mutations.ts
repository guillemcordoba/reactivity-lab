import type { QueryClient } from '@tanstack/svelte-query';

import { readAgain } from '$lib/read-again';

import { profileCommands } from './commands';
import { profileKeys } from './queries';
import type { Profile } from './types';

/** Resolves once the profile has been read again, so it shows the write. */
export async function setMyProfile(client: QueryClient, profile: Profile) {
	await profileCommands.setMyProfile(profile);
	await readAgain(client, profileKeys.mine());
}
