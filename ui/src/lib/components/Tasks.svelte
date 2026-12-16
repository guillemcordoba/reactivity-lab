<script lang="ts">
	import { useLiveQuery } from '@tanstack/svelte-db';

	import type { ProjectStore } from '$lib/projects/store.svelte';

	import TaskRow from './TaskRow.svelte';

	let { project }: { project: ProjectStore } = $props();
	const tasksQuery = useLiveQuery(() => project.tasks);
	const tasks = $derived(tasksQuery.isReady ? tasksQuery.data : undefined);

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

{#if tasks === undefined}
	<p>Loading…</p>
{:else if tasks.length === 0}
	<p data-testid="no-tasks">No tasks yet</p>
{:else}
	<ul>
		{#each tasks as task (task.id)}
			<TaskRow {project} {task} />
		{/each}
	</ul>
{/if}
