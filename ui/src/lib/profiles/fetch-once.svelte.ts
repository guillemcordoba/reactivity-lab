import { FetchedOnce } from '$lib/fetched-once.svelte';

import { profileCommands } from './commands';
import type { ProfilesStore } from './store';

export function createProfilesStore(): ProfilesStore {
	const myProfile = new FetchedOnce(profileCommands.myProfile);
	return {
		myProfile,
		async setMyProfile(profile) {
			const written = await profileCommands.setMyProfile(profile);
			myProfile.update(() => written);
		},
	};
}
