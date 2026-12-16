<script lang="ts">
	import { getProfilesStore } from '$lib/profiles/store.svelte';
	import { fromSignalium } from '$lib/signalium.svelte';

	const profilesStore = getProfilesStore();
	const myProfile = fromSignalium(() => profilesStore.myProfile().value);
	const saving = fromSignalium(() => profilesStore.setMyProfile.isPending);

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const name = draft;
		draft = undefined;
		await profilesStore.setMyProfile.run({ name });
	}
</script>

{#if myProfile.current === undefined}
	<p>Loading…</p>
{:else if myProfile.current === null || draft !== undefined}
	<form onsubmit={save}>
		<input
			data-testid="profile-name-input"
			placeholder="Your name"
			value={draft ?? ''}
			oninput={event => (draft = event.currentTarget.value)}
		/>
		<button
			data-testid="save-profile"
			disabled={draft === undefined || draft.length === 0 || saving.current}
		>
			{myProfile.current === null ? 'Create profile' : 'Save'}
		</button>
	</form>
{:else}
	<div>
		<span data-testid="profile-name">{myProfile.current.name}</span>
		<button
			data-testid="edit-profile"
			onclick={() => (draft = myProfile.current?.name)}
		>
			Edit
		</button>
	</div>
{/if}
