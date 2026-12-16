import { invoke } from '@tauri-apps/api/core';

import { listen } from '@tauri-apps/api/event';

import type { Profile, ProfileEvent } from './types';

/** The profile commands in src-tauri/src/commands.rs, typed, and the events
 * the backend forwards for the profiles handle. */
export const profileCommands = {
	myProfile: () => invoke<Profile | null>('my_profile'),
	setMyProfile: (profile: Profile) =>
		invoke<Profile>('set_my_profile', { profile }),
	listenToProfiles: (handler: (event: ProfileEvent) => void) =>
		listen<ProfileEvent>('profiles', ({ payload }) => handler(payload)),
};
