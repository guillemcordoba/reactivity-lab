<script lang="ts">
	import { createQuery, useQueryClient } from '@tanstack/svelte-query';

	import { setMyProfile } from '$lib/profiles/mutations';
	import { myProfileQuery } from '$lib/profiles/queries';

	const client = useQueryClient();
	const myProfile = createQuery(() => myProfileQuery());

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const name = draft;
		draft = undefined;
		await setMyProfile(client, { name });
	}
</script>

{#if myProfile.data === undefined}
	<p>Loading…</p>
{:else if myProfile.data === null || draft !== undefined}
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
			{myProfile.data === null ? 'Create profile' : 'Save'}
		</button>
	</form>
{:else}
	<div>
		<span data-testid="profile-name">{myProfile.data.name}</span>
		<button
			data-testid="edit-profile"
			onclick={() => (draft = myProfile.data?.name)}
		>
			Edit
		</button>
	</div>
{/if}
