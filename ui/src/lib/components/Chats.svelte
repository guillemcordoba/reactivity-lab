<script lang="ts">
	import { getChatsStore } from '$lib/chats/store.svelte';
	import type { ChatId } from '$lib/chats/types';
	import { fromSignalium } from '$lib/signalium.svelte';

	const chatsStore = getChatsStore();
	const chats = fromSignalium(() => chatsStore.byActivity().value);
	const creating = fromSignalium(() => chatsStore.createChat.isPending);
	const joining = fromSignalium(() => chatsStore.joinChat.isPending);

	let newChatName = $state('');
	let chatIdToJoin = $state('');

	async function createChat(event: SubmitEvent) {
		event.preventDefault();
		const name = newChatName;
		newChatName = '';
		await chatsStore.createChat.run(name);
	}

	async function joinChat(event: SubmitEvent) {
		event.preventDefault();
		const chatId = chatIdToJoin as ChatId;
		chatIdToJoin = '';
		await chatsStore.joinChat.run(chatId);
	}
</script>

<form onsubmit={createChat}>
	<input
		data-testid="new-chat-name"
		placeholder="New chat"
		bind:value={newChatName}
	/>
	<button
		data-testid="create-chat"
		disabled={newChatName.length === 0 || creating.current}
	>
		Create
	</button>
</form>

<form onsubmit={joinChat}>
	<input
		data-testid="join-chat-id"
		placeholder="Id of a chat to join"
		bind:value={chatIdToJoin}
	/>
	<button
		data-testid="join-chat"
		disabled={chatIdToJoin.length === 0 || joining.current}
	>
		Join
	</button>
</form>

{#if chats.current === undefined}
	<p>Loading…</p>
{:else if chats.current.length === 0}
	<p data-testid="no-chats">No chats yet</p>
{:else}
	<ul>
		{#each chats.current as chat (chat.id)}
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
