<script lang="ts">
	import { useLiveQuery } from '@tanstack/svelte-db';

	import MyProfile from '$lib/components/MyProfile.svelte';
	import Projects from '$lib/components/Projects.svelte';
	import { count } from '$lib/count';
	import { getProfilesStore } from '$lib/profiles/store.svelte';
	import { getProjectsStore } from '$lib/projects/store.svelte';

	const profilesStore = getProfilesStore();
	const projectsStore = getProjectsStore();
	const myProfileQuery = useLiveQuery(profilesStore.myProfile);
	const projectsQuery = useLiveQuery(projectsStore.projects);
	const myProfile = $derived(
		myProfileQuery.isReady ? myProfileQuery.data[0] : undefined,
	);
	const projects = $derived(
		projectsQuery.isReady ? projectsQuery.data : undefined,
	);

	// Combines two features here, in the page: their stores never meet.
	const greeting = $derived(
		myProfile && projects
			? `${myProfile.name} · ${count(projects.length, 'project')}`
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
