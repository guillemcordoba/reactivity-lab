<script lang="ts">
	import { appStore } from '$lib/store';
	import type { Task } from '$lib/types';

	let { task }: { task: Task } = $props();

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const text = draft;
		draft = undefined;
		await appStore.updateTask(task.projectId, task.id, text);
	}
</script>

<li data-testid="task">
	{#if draft === undefined}
		<span data-testid="task-text">{task.text}</span>
		<button data-testid="edit-task" onclick={() => (draft = task.text)}>
			Edit
		</button>
		<button
			data-testid="delete-task"
			onclick={() => appStore.deleteTask(task.projectId, task.id)}
		>
			Delete
		</button>
	{:else}
		<form onsubmit={save}>
			<input data-testid="edit-task-input" bind:value={draft} />
			<button data-testid="save-task">Save</button>
		</form>
	{/if}
</li>
