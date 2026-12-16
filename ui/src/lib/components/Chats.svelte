<script lang="ts">
	import { createQuery, useQueryClient } from '@tanstack/svelte-query';

	import { createChat, joinChat } from '$lib/chats/mutations';
	import { chatsByActivityQuery } from '$lib/chats/queries';
	import type { ChatId } from '$lib/chats/types';

	const client = useQueryClient();
	const chats = createQuery(() => chatsByActivityQuery());

	let newChatName = $state('');
	let chatIdToJoin = $state('');

	async function submitChat(event: SubmitEvent) {
		event.preventDefault();
		const name = newChatName;
		newChatName = '';
		await createChat(client, name);
	}

	async function submitJoin(event: SubmitEvent) {
		event.preventDefault();
		const chatId = chatIdToJoin as ChatId;
		chatIdToJoin = '';
		await joinChat(client, chatId);
	}
</script>

<form onsubmit={submitChat}>
	<input
		data-testid="new-chat-name"
		placeholder="New chat"
		bind:value={newChatName}
	/>
	<button data-testid="create-chat" disabled={newChatName.length === 0}>
		Create
	</button>
</form>

<form onsubmit={submitJoin}>
	<input
		data-testid="join-chat-id"
		placeholder="Id of a chat to join"
		bind:value={chatIdToJoin}
	/>
	<button data-testid="join-chat" disabled={chatIdToJoin.length === 0}>
		Join
	</button>
</form>

{#if chats.data === undefined}
	<p>Loading…</p>
{:else if chats.data.length === 0}
	<p data-testid="no-chats">No chats yet</p>
{:else}
	<ul>
		{#each chats.data as chat (chat.id)}
			<li>
				<a data-testid="chat-link" href="/chats/{chat.id}">
					{chat.name || 'Untitled'}
				</a>
				<span data-testid="chat-last-message">
					{chat.lastMessage?.text ?? 'No messages'}
				</span>
			</li>
		{/each}
	</ul>
{/if}
