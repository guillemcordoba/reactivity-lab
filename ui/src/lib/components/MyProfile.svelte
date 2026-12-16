<script lang="ts">
	import { useLiveQuery } from '@tanstack/svelte-db';

	import { getProfilesStore } from '$lib/profiles/store.svelte';

	const profilesStore = getProfilesStore();
	const myProfileQuery = useLiveQuery(profilesStore.myProfile);
	/** `undefined` while loading, `null` if no profile has been created. */
	const myProfile = $derived(
		myProfileQuery.isReady ? (myProfileQuery.data[0] ?? null) : undefined,
	);

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const name = draft;
		draft = undefined;
		await profilesStore.setMyProfile({ name });
	}
</script>

{#if myProfile === undefined}
	<p>Loading…</p>
{:else if myProfile === null || draft !== undefined}
	<form onsubmit={save}>
		<input
			data-testid="profile-name-input"
			placeholder="Your name"
			value={draft ?? ''}
			oninput={event => (draft = event.currentTarget.value)}
		/>
		<button
			data-testid="save-profile"
			disabled={draft === undefined || draft.length === 0}
		>
			{myProfile === null ? 'Create profile' : 'Save'}
		</button>
	</form>
{:else}
	<div>
		<span data-testid="profile-name">{myProfile.name}</span>
		<button
			data-testid="edit-profile"
			onclick={() => (draft = myProfile?.name)}
		>
			Edit
		</button>
	</div>
{/if}
