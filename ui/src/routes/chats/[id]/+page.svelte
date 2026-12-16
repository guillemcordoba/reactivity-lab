<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { getChatsStore } from '$lib/chats/store.svelte';
	import type { ChatId } from '$lib/chats/types';
	import Messages from '$lib/components/Messages.svelte';
	import RenameChat from '$lib/components/RenameChat.svelte';

	const chatsStore = getChatsStore();
	const chats = chatsStore.chats;
	const chatId = $derived(page.params.id as ChatId);
	const chat = $derived(chatsStore.chat(chatId));
	const summary = $derived($chats?.find(summary => summary.id === chatId));

	async function leave() {
		await chatsStore.leaveChat(chatId);
		await goto('/');
	}
</script>

<a data-testid="back" href="/">← Chats</a>

{#if $chats !== undefined && summary === undefined}
	<p data-testid="not-in-chat">You are not in this chat</p>
{:else}
	<h1 data-testid="chat-name">{summary?.name || 'Untitled'}</h1>
	<p>Id to join with: <code data-testid="chat-id">{chatId}</code></p>

	<RenameChat {chat} name={summary?.name ?? ''} />

	<Messages {chat} />

	<button data-testid="leave-chat" onclick={leave}>Leave chat</button>
{/if}
