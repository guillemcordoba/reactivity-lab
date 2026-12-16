<script lang="ts">
	import { createInfiniteQuery, useQueryClient } from '@tanstack/svelte-query';

	import { createMessage } from '$lib/chats/mutations';
	import { messagePagesQuery } from '$lib/chats/queries';
	import type { ChatId } from '$lib/chats/types';

	import MessageRow from './MessageRow.svelte';

	let { chatId }: { chatId: ChatId } = $props();
	const client = useQueryClient();
	const messages = createInfiniteQuery(() => messagePagesQuery(chatId));

	let newMessageText = $state('');

	async function submitMessage(event: SubmitEvent) {
		event.preventDefault();
		const text = newMessageText;
		newMessageText = '';
		await createMessage(client, chatId, text);
	}
</script>

{#if messages.data === undefined}
	<p>Loading…</p>
{:else}
	{#if messages.hasNextPage}
		<button
			data-testid="load-older"
			disabled={messages.isFetchingNextPage}
			onclick={() => messages.fetchNextPage()}
		>
			Load older
		</button>
	{/if}
	{#if messages.data.length === 0}
		<p data-testid="no-messages">No messages yet</p>
	{:else}
		<ul>
			{#each messages.data as { id } (id)}
				<MessageRow {chatId} messageId={id} />
			{/each}
		</ul>
	{/if}
{/if}

<form onsubmit={submitMessage}>
	<input
		data-testid="new-message-text"
		placeholder="Message"
		bind:value={newMessageText}
	/>
	<button data-testid="create-message" disabled={newMessageText.length === 0}>
		Send
	</button>
</form>
