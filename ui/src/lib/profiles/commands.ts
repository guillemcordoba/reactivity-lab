import { invoke } from '@tauri-apps/api/core';

import type { Profile } from './types';

/** The profile commands in src-tauri/src/commands.rs, typed. */
export const profileCommands = {
	myProfile: () => invoke<Profile | null>('my_profile'),
	setMyProfile: (profile: Profile) =>
		invoke<Profile>('set_my_profile', { profile }),
};
