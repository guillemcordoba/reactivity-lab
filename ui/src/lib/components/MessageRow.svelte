<script lang="ts">
	import { createQuery, useQueryClient } from '@tanstack/svelte-query';

	import { deleteMessage, editMessage } from '$lib/chats/mutations';
	import { messageQuery } from '$lib/chats/queries';
	import type { ChatId, MessageId } from '$lib/chats/types';

	let { chatId, messageId }: { chatId: ChatId; messageId: MessageId } =
		$props();
	const client = useQueryClient();
	// Each row reads its own message: an edit reads only this one.
	const message = createQuery(() => messageQuery(messageId));

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const text = draft;
		draft = undefined;
		await editMessage(client, chatId, messageId, text);
	}
</script>

{#if message.data}
	<li data-testid="message">
		{#if draft === undefined}
			<span data-testid="message-text">{message.data.text}</span>
			<button
				data-testid="edit-message"
				onclick={() => (draft = message.data?.text)}
			>
				Edit
			</button>
			<button
				data-testid="delete-message"
				onclick={() => deleteMessage(client, chatId, messageId)}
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
{/if}
