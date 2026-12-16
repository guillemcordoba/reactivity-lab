<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { getChatsStore } from '$lib/chats/store.svelte';
	import type { ChatId } from '$lib/chats/types';
	import { fromSignalium } from '$lib/signalium.svelte';
	import Messages from '$lib/components/Messages.svelte';
	import RenameChat from '$lib/components/RenameChat.svelte';

	const chatsStore = getChatsStore();
	const chatId = $derived(page.params.id as ChatId);
	const chat = $derived(chatsStore.chat(chatId));
	const chats = fromSignalium(() => chatsStore.chats().value);
	const summary = $derived(
		chats.current?.find(summary => summary.id === chatId),
	);

	async function leave() {
		await chatsStore.leaveChat.run(chatId);
		await goto('/');
	}
</script>

<a data-testid="back" href="/">← Chats</a>

{#if chats.current !== undefined && summary === undefined}
	<p data-testid="not-in-chat">You are not in this chat</p>
{:else}
	<h1 data-testid="chat-name">{summary?.name || 'Untitled'}</h1>
	<p>Id to join with: <code data-testid="chat-id">{chatId}</code></p>

	<RenameChat {chat} name={summary?.name ?? ''} />

	<Messages {chat} />

	<button data-testid="leave-chat" onclick={leave}>Leave chat</button>
{/if}
