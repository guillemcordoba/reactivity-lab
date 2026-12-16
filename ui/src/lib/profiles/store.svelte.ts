import { createContext } from 'svelte';

import { LiveQuery } from '$lib/live-query.svelte';

import { profileCommands } from './commands';
import type { Profile, ProfileEvent } from './types';

/** This node's own profile. Mirrors `ProfilesHandle`. */
export class ProfilesStore {
	/** `null` if no profile has been created yet. */
	readonly myProfile = new LiveQuery<Profile | null, ProfileEvent>({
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
