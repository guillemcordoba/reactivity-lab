import { createContext } from 'svelte';

import type { FetchedOnce } from '$lib/fetched-once.svelte';

import type { Profile } from './types';

/** This node's own profile. Mirrors `ProfilesHandle`. */
export interface ProfilesStore {
	/** `null` once loaded if no profile has been created yet. */
	readonly myProfile: FetchedOnce<Profile | null>;
	setMyProfile(profile: Profile): Promise<void>;
}

export const [getProfilesStore, setProfilesStore] =
	createContext<ProfilesStore>();
