<script lang="ts">
	import type { ProjectStore } from '$lib/projects/store.svelte';
	import type { Task } from '$lib/projects/types';

	let { project, task }: { project: ProjectStore; task: Task } = $props();

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const text = draft;
		draft = undefined;
		await project.updateTask(task.id, text);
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
			onclick={() => project.deleteTask(task.id)}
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
