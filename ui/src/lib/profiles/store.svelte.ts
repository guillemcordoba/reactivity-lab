import { task } from 'signalium';
import { createContext } from 'svelte';

import { loadAndListen } from '$lib/load-and-listen';

import { profileCommands } from './commands';
import type { Profile, ProfileEvent } from './types';

/** This node's own profile. Mirrors `ProfilesHandle`. */
export class ProfilesStore {
	/** `null` if no profile has been created yet. */
	readonly myProfile = loadAndListen<Profile | null, ProfileEvent>({
		load: profileCommands.myProfile,
		listen: profileCommands.listenToProfiles,
	});

	readonly setMyProfile = task(
		async (profile: Profile) => {
			await profileCommands.setMyProfile(profile);
			await this.myProfile.reload();
		},
		{ throwIfRunning: true },
	);
}

export const [getProfilesStore, setProfilesStore] =
	createContext<ProfilesStore>();
