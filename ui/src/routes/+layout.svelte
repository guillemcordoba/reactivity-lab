<script lang="ts">
	import { ProfilesStore, setProfilesStore } from '$lib/profiles/store.svelte';
	import { ChatsStore, setChatsStore } from '$lib/chats/store.svelte';

	let { children } = $props();

	// Each feature's store, created once for the app. A component reaches only
	// the stores it uses, through their contexts.
	setProfilesStore(new ProfilesStore());
	setChatsStore(new ChatsStore());
</script>

<main>
	<!-- One boundary for the whole app: its pending snippet shows until the
	     first reads resolve, its failed snippet if one throws. -->
	<svelte:boundary>
		{@render children()}
		{#snippet pending()}
			<p>Loading…</p>
		{/snippet}
		{#snippet failed(error)}
			<p role="alert">{String(error)}</p>
		{/snippet}
	</svelte:boundary>
</main>

<style>
	:global(body) {
		margin: 0;
		font-family: system-ui, sans-serif;
	}
	main {
		display: flex;
		flex-direction: column;
		gap: 1rem;
		padding: 1rem;
		max-width: 32rem;
		margin-inline: auto;
	}
	:global(form) {
		display: flex;
		gap: 0.5rem;
	}
	:global(form input) {
		flex: 1;
	}
	:global(ul) {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		padding: 0;
		list-style: none;
	}
</style>
