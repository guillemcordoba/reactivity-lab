<script lang="ts">
	import { useQueryClient } from '@tanstack/svelte-query';

	import { deleteMessage, editMessage } from '$lib/chats/mutations';
	import type { ChatId, Message } from '$lib/chats/types';

	let { chatId, message }: { chatId: ChatId; message: Message } = $props();
	const client = useQueryClient();

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const text = draft;
		draft = undefined;
		await editMessage(client, chatId, message.id, text);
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
			onclick={() => deleteMessage(client, chatId, message.id)}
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
