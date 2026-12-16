import { createCollection } from '@tanstack/svelte-db';
import { createContext } from 'svelte';

import { tauriCollectionOptions } from '$lib/tauri-collection';

import { profileCommands } from './commands';
import type { Profile, ProfileEvent } from './types';

const MY_PROFILE = 'me';

/** This node's own profile. Mirrors `ProfilesHandle`. */
export class ProfilesStore {
	/** One row, or none if no profile has been created yet. */
	readonly myProfile = createCollection(
		tauriCollectionOptions<Profile, ProfileEvent>({
			id: 'my-profile',
			getKey: () => MY_PROFILE,
			load: async () => {
				const profile = await profileCommands.myProfile();
				return profile ? [profile] : [];
			},
			listen: profileCommands.listenToProfiles,
			changeOf: event => ({ type: 'upsert', value: event.profile }),
		}),
	);

	async setMyProfile(profile: Profile) {
		const written = await profileCommands.setMyProfile(profile);
		this.myProfile.utils.apply({ type: 'upsert', value: written });
	}
}

export const [getProfilesStore, setProfilesStore] =
	createContext<ProfilesStore>();
