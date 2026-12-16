// Hand-written mirrors of the Rust types in crates/chat-node/src/profiles.

export interface Profile {
	name: string;
}

export type ProfileEvent = { type: 'profileSet'; profile: Profile };
