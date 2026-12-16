import { type Setter, createSignal, flush } from '@solidjs/signals';
import { createContext } from 'svelte';

import { profileCommands } from './commands';
import type { Profile } from './types';

/** This node's own profile. Mirrors `ProfilesHandle`. Listens for as long
 * as the app lives, and reduces each event into its signal. */
export class ProfilesStore {
	/** `undefined` until loaded, `null` if no profile has been created yet. */
	readonly myProfile: () => Profile | null | undefined;
	#setMyProfile: Setter<Profile | null | undefined>;
	#loading: Promise<void> | undefined;
	#loadAgain = false;

	constructor() {
		[this.myProfile, this.#setMyProfile] = createSignal<Profile | null>();
		profileCommands
			.listenToProfiles(event => {
				if (this.myProfile() !== undefined) this.#setMyProfile(event.profile);
				// An event before the first load finished: read again.
				else this.load();
			})
			.then(() => this.load());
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
					this.#setMyProfile(await profileCommands.myProfile());
					flush();
				} while (this.#loadAgain);
			} finally {
				this.#loading = undefined;
			}
		})();
		return this.#loading;
	}

	async setMyProfile(profile: Profile) {
		this.#setMyProfile(await profileCommands.setMyProfile(profile));
		// Solid applies writes on its next flush: apply this one before
		// resolving.
		flush();
	}
}

export const [getProfilesStore, setProfilesStore] =
	createContext<ProfilesStore>();
