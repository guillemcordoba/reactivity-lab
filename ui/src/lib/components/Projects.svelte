<script lang="ts">
	import { count } from '$lib/count';
	import { getProjectsStore } from '$lib/projects/store';
	import type { ProjectId } from '$lib/projects/types';

	const projectsStore = getProjectsStore();
	const projects = projectsStore.projects;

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

{#if projects.error !== undefined}
	<p role="alert">{String(projects.error)}</p>
{:else if projects.current === undefined}
	<p>Loading…</p>
{:else if projects.current.length === 0}
	<p data-testid="no-projects">No projects yet</p>
{:else}
	<ul>
		{#each projects.current as project (project.id)}
			{@const taskCount = projectsStore.project(project.id).taskCount}
			<li>
				<a data-testid="project-link" href="/projects/{project.id}">
					{project.name || 'Untitled'}
				</a>
				<span data-testid="project-row-task-count">
					{taskCount === undefined ? '…' : count(taskCount, 'task')}
				</span>
			</li>
		{/each}
	</ul>
	{#if projectsStore.totalTasks !== undefined}
		<p data-testid="projects-total">
			{count(projectsStore.totalTasks, 'task')} across {count(
				projects.current.length,
				'project',
			)}
		</p>
	{/if}
{/if}
