<script lang="ts">
	import MyProfile from '$lib/components/MyProfile.svelte';
	import Projects from '$lib/components/Projects.svelte';
	import { count } from '$lib/count';
	import { getProfilesStore } from '$lib/profiles/store';
	import { getProjectsStore } from '$lib/projects/store';

	const myProfile = getProfilesStore().myProfile;
	const projects = getProjectsStore().projects;

	// Combines two features here, in the page: their stores never meet.
	const greeting = $derived(
		myProfile.current && projects.current
			? `${myProfile.current.name} · ${count(projects.current.length, 'project')}`
			: undefined,
	);
</script>

{#if greeting !== undefined}
	<p data-testid="greeting">{greeting}</p>
{/if}

<h2>My profile</h2>
<MyProfile />

<h2>Projects</h2>
<Projects />
