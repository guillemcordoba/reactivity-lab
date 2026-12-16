<script lang="ts">
	import { getChatsStore } from '$lib/chats/store.svelte';
	import type { ChatId } from '$lib/chats/types';

	const chatsStore = getChatsStore();

	let newChatName = $state('');
	let chatIdToJoin = $state('');

	async function createChat(event: SubmitEvent) {
		event.preventDefault();
		const name = newChatName;
		newChatName = '';
		await chatsStore.createChat(name);
	}

	async function joinChat(event: SubmitEvent) {
		event.preventDefault();
		const chatId = chatIdToJoin as ChatId;
		chatIdToJoin = '';
		await chatsStore.joinChat(chatId);
	}
</script>

<form onsubmit={createChat}>
	<input
		data-testid="new-chat-name"
		placeholder="New chat"
		bind:value={newChatName}
	/>
	<button data-testid="create-chat" disabled={newChatName.length === 0}>
		Create
	</button>
</form>

<form onsubmit={joinChat}>
	<input
		data-testid="join-chat-id"
		placeholder="Id of a chat to join"
		bind:value={chatIdToJoin}
	/>
	<button data-testid="join-chat" disabled={chatIdToJoin.length === 0}>
		Join
	</button>
</form>

{#if chatsStore.byActivity === undefined}
	<p>Loading…</p>
{:else if chatsStore.byActivity.length === 0}
	<p data-testid="no-chats">No chats yet</p>
{:else}
	<ul>
		{#each chatsStore.byActivity as chat (chat.id)}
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
