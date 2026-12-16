<script lang="ts">
	import { ProfilesStore, setProfilesStore } from '$lib/profiles/store.svelte';
	import { ProjectsStore, setProjectsStore } from '$lib/projects/store.svelte';

	let { children } = $props();

	// Each feature's store, created once for the app. A component reaches only
	// the stores it uses, through their contexts.
	setProfilesStore(new ProfilesStore());
	setProjectsStore(new ProjectsStore());
</script>

<main>
	{@render children()}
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
