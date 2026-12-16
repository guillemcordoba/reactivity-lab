import { invoke } from '@tauri-apps/api/core';

import { type Missed, listenToHandle } from '$lib/events';

import type { Profile, ProfileEvent } from './types';

/** The profile commands in src-tauri/src/commands.rs, typed, and the events
 * the backend forwards for the profiles handle. */
export const profileCommands = {
	myProfile: () => invoke<Profile | null>('my_profile'),
	setMyProfile: (profile: Profile) =>
		invoke<Profile>('set_my_profile', { profile }),
	listenToProfiles: (handler: (event: ProfileEvent | Missed) => void) =>
		listenToHandle('profiles', handler),
};
