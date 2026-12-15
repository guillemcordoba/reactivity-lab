<script lang="ts">
	import { todoStore } from '$lib/store';

	import TodoRow from './TodoRow.svelte';

	const todos = todoStore.todos();

	let newTodoText = $state('');

	async function addTodo(event: SubmitEvent) {
		event.preventDefault();
		const text = newTodoText;
		newTodoText = '';
		await todoStore.addTodo(text);
	}
</script>

<form onsubmit={addTodo}>
	<input
		data-testid="new-todo-text"
		placeholder="New todo"
		bind:value={newTodoText}
	/>
	<button data-testid="add-todo" disabled={newTodoText.length === 0}>Add</button
	>
</form>

{#if todos.error !== undefined}
	<p role="alert">{String(todos.error)}</p>
{:else if todos.current === undefined}
	<p>Loading…</p>
{:else if todos.current.length === 0}
	<p data-testid="no-todos">No todos yet</p>
{:else}
	<ul>
		{#each todos.current as todo (todo.id)}
			<TodoRow {todo} />
		{/each}
	</ul>
{/if}
