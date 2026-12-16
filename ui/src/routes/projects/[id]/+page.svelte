<script lang="ts">
	import { useLiveQuery } from '@tanstack/svelte-db';

	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import RenameProject from '$lib/components/RenameProject.svelte';
	import Tasks from '$lib/components/Tasks.svelte';
	import { count } from '$lib/count';
	import { getProjectsStore } from '$lib/projects/store.svelte';
	import type { ProjectId } from '$lib/projects/types';

	const projectsStore = getProjectsStore();
	const projectId = $derived(page.params.id as ProjectId);
	const projectsQuery = useLiveQuery(projectsStore.projects);
	const projects = $derived(
		projectsQuery.isReady ? projectsQuery.data : undefined,
	);
	const project = $derived(projectsStore.project(projectId));
	const countQuery = useLiveQuery(() => project.taskCount);
	const taskCount = $derived(
		countQuery.isReady ? (countQuery.data[0]?.count ?? 0) : undefined,
	);
	const summary = $derived(projects?.find(summary => summary.id === projectId));

	async function leave() {
		await projectsStore.leaveProject(projectId);
		await goto('/');
	}
</script>

<a data-testid="back" href="/">← Projects</a>

{#if projects !== undefined && summary === undefined}
	<p data-testid="not-in-project">You are not in this project</p>
{:else}
	<h1 data-testid="project-name">{summary?.name || 'Untitled'}</h1>
	{#if taskCount !== undefined}
		<p data-testid="project-task-count">{count(taskCount, 'task')}</p>
	{/if}
	<p>Id to join with: <code data-testid="project-id">{projectId}</code></p>

	<RenameProject {project} name={summary?.name ?? ''} />

	<Tasks {project} />

	<button data-testid="leave-project" onclick={leave}>Leave project</button>
{/if}
