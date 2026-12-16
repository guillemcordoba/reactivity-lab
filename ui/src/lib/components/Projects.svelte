<script lang="ts">
	import { useLiveQuery } from '@tanstack/svelte-db';

	import { count } from '$lib/count';

	import TaskCount from './TaskCount.svelte';
	import { getProjectsStore } from '$lib/projects/store.svelte';
	import type { ProjectId } from '$lib/projects/types';

	const projectsStore = getProjectsStore();
	const projectsQuery = useLiveQuery(projectsStore.projects);
	const projects = $derived(
		projectsQuery.isReady ? projectsQuery.data : undefined,
	);
	// One query over every listed project's tasks, built again when the list
	// changes; none while there are no projects.
	const allTasks = useLiveQuery(
		q =>
			projects?.length
				? projectsStore.allTasks(
						q,
						projects.map(project => project.id),
					)
				: undefined,
		[() => projects],
	);
	const totalTasks = $derived(
		projects?.length === 0
			? 0
			: allTasks.isReady
				? allTasks.data.length
				: undefined,
	);

	let newProjectName = $state('');
	let projectIdToJoin = $state('');

	async function createProject(event: SubmitEvent) {
		event.preventDefault();
		const name = newProjectName;
		newProjectName = '';
		await projectsStore.createProject(name);
	}

	async function joinProject(event: SubmitEvent) {
		event.preventDefault();
		const projectId = projectIdToJoin as ProjectId;
		projectIdToJoin = '';
		await projectsStore.joinProject(projectId);
	}
</script>

<form onsubmit={createProject}>
	<input
		data-testid="new-project-name"
		placeholder="New project"
		bind:value={newProjectName}
	/>
	<button data-testid="create-project" disabled={newProjectName.length === 0}>
		Create
	</button>
</form>

<form onsubmit={joinProject}>
	<input
		data-testid="join-project-id"
		placeholder="Id of a project to join"
		bind:value={projectIdToJoin}
	/>
	<button data-testid="join-project" disabled={projectIdToJoin.length === 0}>
		Join
	</button>
</form>

{#if projects === undefined}
	<p>Loading…</p>
{:else if projects.length === 0}
	<p data-testid="no-projects">No projects yet</p>
{:else}
	<ul>
		{#each projects as project (project.id)}
			<li>
				<a data-testid="project-link" href="/projects/{project.id}">
					{project.name || 'Untitled'}
				</a>
				<TaskCount project={projectsStore.project(project.id)} />
			</li>
		{/each}
	</ul>
	{#if totalTasks !== undefined}
		<p data-testid="projects-total">
			{count(totalTasks, 'task')} across {count(projects.length, 'project')}
		</p>
	{/if}
{/if}
