<script lang="ts">
	import { count } from '$lib/count';
	import { getProjectsStore } from '$lib/projects/store.svelte';
	import { fromSolid } from '$lib/solid.svelte';
	import type { ProjectId } from '$lib/projects/types';

	const projectsStore = getProjectsStore();
	const projects = fromSolid(projectsStore.projects);
	const totalTasks = fromSolid(projectsStore.totalTasks);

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

{#if projects.current === undefined}
	<p>Loading…</p>
{:else if projects.current.length === 0}
	<p data-testid="no-projects">No projects yet</p>
{:else}
	<ul>
		{#each projects.current as project (project.id)}
			{@const taskCount = fromSolid(
				projectsStore.project(project.id).taskCount,
			)}
			<li>
				<a data-testid="project-link" href="/projects/{project.id}">
					{project.name || 'Untitled'}
				</a>
				<span data-testid="project-row-task-count">
					{taskCount.current === undefined
						? '…'
						: count(taskCount.current, 'task')}
				</span>
			</li>
		{/each}
	</ul>
	{#if totalTasks.current !== undefined}
		<p data-testid="projects-total">
			{count(totalTasks.current, 'task')} across {count(
				projects.current.length,
				'project',
			)}
		</p>
	{/if}
{/if}
