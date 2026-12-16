import { createContext } from 'svelte';

import { profileCommands } from './commands';
import type { Profile } from './types';

/** This node's own profile. Mirrors `ProfilesHandle`. Listens for as long
 * as the app lives, and loads again on any event. */
export class ProfilesStore {
	/** `undefined` until loaded, `null` if no profile has been created yet. */
	myProfile = $state<Profile | null>();
	#loading: Promise<void> | undefined;
	#loadAgain = false;

	constructor() {
		profileCommands.listenToProfiles(() => this.load()).then(() => this.load());
	}

	/** One load at a time: asked for during a load, it reads once more after
	 * it, so what it ends with is at least as new as the ask. */
	load(): Promise<void> {
		if (this.#loading) {
			this.#loadAgain = true;
			return this.#loading;
		}
		this.#loading = (async () => {
			try {
				do {
					this.#loadAgain = false;
					this.myProfile = await profileCommands.myProfile();
				} while (this.#loadAgain);
			} finally {
				this.#loading = undefined;
			}
		})();
		return this.#loading;
	}

	async setMyProfile(profile: Profile) {
		await profileCommands.setMyProfile(profile);
		await this.load();
	}
}

export const [getProfilesStore, setProfilesStore] =
	createContext<ProfilesStore>();
