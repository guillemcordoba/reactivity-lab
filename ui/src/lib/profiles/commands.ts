import { listen } from '@tauri-apps/api/event';

import { mutate, query } from '$lib/graphql-client';
import { graphql } from '$lib/gql';

import type { Profile, ProfileEvent } from './types';

const MyProfile = graphql(`
	query MyProfile {
		myProfile {
			name
		}
	}
`);

const SetMyProfile = graphql(`
	mutation SetMyProfile($name: String!) {
		setMyProfile(profile: { name: $name }) {
			name
		}
	}
`);

/** The profile operations, typed from the schema, and the events the
 * backend forwards for the profiles handle. */
export const profileCommands = {
	myProfile: async (): Promise<Profile | null> =>
		(await query(MyProfile, {})).myProfile ?? null,
	setMyProfile: async ({ name }: Profile): Promise<Profile> =>
		(await mutate(SetMyProfile, { name })).setMyProfile,
	listenToProfiles: (handler: (event: ProfileEvent) => void) =>
		listen<ProfileEvent>('profiles', ({ payload }) => handler(payload)),
};
