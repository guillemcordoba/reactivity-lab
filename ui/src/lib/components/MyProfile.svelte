<script lang="ts">
	import { getProfilesStore } from '$lib/profiles/store.svelte';

	const profilesStore = getProfilesStore();

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const name = draft;
		draft = undefined;
		await profilesStore.setMyProfile({ name });
	}
</script>

{#if profilesStore.myProfile === undefined}
	<p>Loading…</p>
{:else if profilesStore.myProfile === null || draft !== undefined}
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
			{profilesStore.myProfile === null ? 'Create profile' : 'Save'}
		</button>
	</form>
{:else}
	<div>
		<span data-testid="profile-name">{profilesStore.myProfile.name}</span>
		<button
			data-testid="edit-profile"
			onclick={() => (draft = profilesStore.myProfile?.name)}
		>
			Edit
		</button>
	</div>
{/if}
