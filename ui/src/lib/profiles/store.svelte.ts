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
		reduce: (_profile, event) => event.profile,
	});

	async setMyProfile(profile: Profile) {
		const written = await profileCommands.setMyProfile(profile);
		this.myProfile.apply({ type: 'profileSet', profile: written });
	}
}

export const [getProfilesStore, setProfilesStore] =
	createContext<ProfilesStore>();
