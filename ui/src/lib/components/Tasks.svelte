<script lang="ts">
	import { appStore } from '$lib/store';
	import type { ProjectId } from '$lib/types';

	import TaskRow from './TaskRow.svelte';

	let { projectId }: { projectId: ProjectId } = $props();

	const tasks = $derived(appStore.tasks(projectId));

	let newTaskText = $state('');

	async function addTask(event: SubmitEvent) {
		event.preventDefault();
		const text = newTaskText;
		newTaskText = '';
		await appStore.addTask(projectId, text);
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

{#if tasks.error !== undefined}
	<p role="alert">{String(tasks.error)}</p>
{:else if tasks.current === undefined}
	<p>Loading…</p>
{:else if tasks.current.length === 0}
	<p data-testid="no-tasks">No tasks yet</p>
{:else}
	<ul>
		{#each tasks.current as task (task.id)}
			<TaskRow {task} />
		{/each}
	</ul>
{/if}
