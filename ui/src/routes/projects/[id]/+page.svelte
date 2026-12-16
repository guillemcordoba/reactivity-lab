<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import RenameProject from '$lib/components/RenameProject.svelte';
	import Tasks from '$lib/components/Tasks.svelte';
	import { count } from '$lib/count';
	import { getProjectsStore } from '$lib/projects/store.svelte';
	import { fromSolid } from '$lib/solid.svelte';
	import type { ProjectId } from '$lib/projects/types';

	const projectsStore = getProjectsStore();
	const projectId = $derived(page.params.id as ProjectId);
	const projects = fromSolid(projectsStore.projects);
	const project = $derived(projectsStore.project(projectId));
	const taskCount = $derived(fromSolid(project.taskCount));
	const summary = $derived(
		projects.current?.find(summary => summary.id === projectId),
	);

	async function leave() {
		await projectsStore.leaveProject(projectId);
		await goto('/');
	}
</script>

<a data-testid="back" href="/">← Projects</a>

{#if projects.current !== undefined && summary === undefined}
	<p data-testid="not-in-project">You are not in this project</p>
{:else}
	<h1 data-testid="project-name">{summary?.name || 'Untitled'}</h1>
	{#if taskCount.current !== undefined}
		<p data-testid="project-task-count">{count(taskCount.current, 'task')}</p>
	{/if}
	<p>Id to join with: <code data-testid="project-id">{projectId}</code></p>

	<RenameProject {project} name={summary?.name ?? ''} />

	<Tasks {project} />

	<button data-testid="leave-project" onclick={leave}>Leave project</button>
{/if}
