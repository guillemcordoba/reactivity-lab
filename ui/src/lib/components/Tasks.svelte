<script lang="ts">
	import type { ProjectStore } from '$lib/projects/store';

	import TaskRow from './TaskRow.svelte';

	let { project }: { project: ProjectStore } = $props();

	let newTaskText = $state('');

	async function addTask(event: SubmitEvent) {
		event.preventDefault();
		const text = newTaskText;
		newTaskText = '';
		await project.addTask(text);
	}
</script>

<form onsubmit={addTask}>
	<input
		data-testid="new-task-text"
		placeholder="New task"
		bind:value={newTaskText}
	/>
	<button data-testid="add-task" disabled={newTaskText.length === 0}>Add</button
	>
</form>

{#if project.tasks.error !== undefined}
	<p role="alert">{String(project.tasks.error)}</p>
{:else if project.tasks.current === undefined}
	<p>Loading…</p>
{:else if project.tasks.current.length === 0}
	<p data-testid="no-tasks">No tasks yet</p>
{:else}
	<ul>
		{#each project.tasks.current as task (task.id)}
			<TaskRow {project} {task} />
		{/each}
	</ul>
{/if}
