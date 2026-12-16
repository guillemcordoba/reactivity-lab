// Hand-written mirrors of the Rust types in crates/projects-node/src/profiles.

export interface Profile {
	name: string;
}

export type ProfileEvent = { type: 'profileSet'; profile: Profile };
