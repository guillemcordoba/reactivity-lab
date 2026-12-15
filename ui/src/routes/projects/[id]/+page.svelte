<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import RenameProject from '$lib/components/RenameProject.svelte';
	import Tasks from '$lib/components/Tasks.svelte';
	import { appStore } from '$lib/store';
	import type { ProjectId } from '$lib/types';

	const projectId = $derived(page.params.id as ProjectId);
	const projects = appStore.projects();
	const project = $derived(
		projects.current?.find(project => project.id === projectId),
	);

	async function leave() {
		await appStore.leaveProject(projectId);
		await goto('/');
	}
</script>

<a data-testid="back" href="/">← Projects</a>

{#if projects.current !== undefined && project === undefined}
	<p data-testid="not-in-project">You are not in this project</p>
{:else}
	<h1 data-testid="project-name">{project?.name || 'Untitled'}</h1>
	<p>Id to join with: <code data-testid="project-id">{projectId}</code></p>

	<RenameProject {projectId} name={project?.name ?? ''} />

	<Tasks {projectId} />

	<button data-testid="leave-project" onclick={leave}>Leave project</button>
{/if}
