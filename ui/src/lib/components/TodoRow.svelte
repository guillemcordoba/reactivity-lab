<script lang="ts">
	import { todoStore } from '$lib/store';
	import type { Todo } from '$lib/types';

	let { todo }: { todo: Todo } = $props();

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const text = draft;
		draft = undefined;
		await todoStore.updateTodo(todo.id, text);
	}
</script>

<li data-testid="todo">
	{#if draft === undefined}
		<span data-testid="todo-text">{todo.text}</span>
		<button data-testid="edit-todo" onclick={() => (draft = todo.text)}>
			Edit
		</button>
		<button
			data-testid="delete-todo"
			onclick={() => todoStore.deleteTodo(todo.id)}
		>
			Delete
		</button>
	{:else}
		<form onsubmit={save}>
			<input data-testid="edit-todo-input" bind:value={draft} />
			<button data-testid="save-todo">Save</button>
		</form>
	{/if}
</li>
