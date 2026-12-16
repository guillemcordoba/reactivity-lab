<script lang="ts">
	import type { ChatStore } from '$lib/chats/store.svelte';
	import type { Message } from '$lib/chats/types';

	let { chat, message }: { chat: ChatStore; message: Message } = $props();

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const text = draft;
		draft = undefined;
		await chat.editMessage(message.id, text);
	}
</script>

<li data-testid="message">
	{#if draft === undefined}
		<span data-testid="message-text">{message.text}</span>
		<button data-testid="edit-message" onclick={() => (draft = message.text)}>
			Edit
		</button>
		<button
			data-testid="delete-message"
			onclick={() => chat.deleteMessage(message.id)}
		>
			Delete
		</button>
	{:else}
		<form onsubmit={save}>
			<input data-testid="edit-message-input" bind:value={draft} />
			<button data-testid="save-message">Save</button>
		</form>
	{/if}
</li>
