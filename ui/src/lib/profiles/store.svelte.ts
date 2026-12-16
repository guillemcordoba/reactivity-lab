import { createContext } from 'svelte';

import { profileCommands } from './commands';
import type { Profile } from './types';

/** This node's own profile. Mirrors `ProfilesHandle`. Fetched once, when
 * created: only its own writes reach it. */
export class ProfilesStore {
	/** `undefined` until loaded, `null` if no profile has been created yet. */
	myProfile = $state<Profile | null>();

	constructor() {
		this.load();
	}

	async load() {
		this.myProfile = await profileCommands.myProfile();
	}

	async setMyProfile(profile: Profile) {
		this.myProfile = await profileCommands.setMyProfile(profile);
	}
}

export const [getProfilesStore, setProfilesStore] =
	createContext<ProfilesStore>();
