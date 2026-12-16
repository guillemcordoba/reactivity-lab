<script lang="ts">
	import { createQuery, useQueryClient } from '@tanstack/svelte-query';

	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { leaveChat } from '$lib/chats/mutations';
	import { chatsQuery } from '$lib/chats/queries';
	import type { ChatId } from '$lib/chats/types';
	import Messages from '$lib/components/Messages.svelte';
	import RenameChat from '$lib/components/RenameChat.svelte';

	const client = useQueryClient();
	const chatId = $derived(page.params.id as ChatId);
	const chats = createQuery(() => chatsQuery());
	const summary = $derived(chats.data?.find(summary => summary.id === chatId));

	async function leave() {
		await leaveChat(client, chatId);
		await goto('/');
	}
</script>

<a data-testid="back" href="/">← Chats</a>

{#if chats.data !== undefined && summary === undefined}
	<p data-testid="not-in-chat">You are not in this chat</p>
{:else}
	<h1 data-testid="chat-name">{summary?.name || 'Untitled'}</h1>
	<p>Id to join with: <code data-testid="chat-id">{chatId}</code></p>

	<RenameChat {chatId} name={summary?.name ?? ''} />

	<Messages {chatId} />

	<button data-testid="leave-chat" onclick={leave}>Leave chat</button>
{/if}
