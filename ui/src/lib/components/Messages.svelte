<script lang="ts">
	import type { ChatStore } from '$lib/chats/store.svelte';

	import MessageRow from './MessageRow.svelte';

	let { chat }: { chat: ChatStore } = $props();
	// A store's `$` subscription needs a top-level name.
	const messageWindow = $derived(chat.window);
	const messages = $derived(chat.messages);

	let newMessageText = $state('');
	let loadingOlder = $state(false);

	async function createMessage(event: SubmitEvent) {
		event.preventDefault();
		const text = newMessageText;
		newMessageText = '';
		await chat.createMessage(text);
	}

	async function loadOlder() {
		loadingOlder = true;
		try {
			await chat.loadOlder();
		} finally {
			loadingOlder = false;
		}
	}
</script>

{#if $messages === undefined}
	<p>Loading…</p>
{:else}
	{#if $messageWindow && $messageWindow.from !== null}
		<button
			data-testid="load-older"
			disabled={loadingOlder}
			onclick={loadOlder}
		>
			Load older
		</button>
	{/if}
	{#if $messages.length === 0}
		<p data-testid="no-messages">No messages yet</p>
	{:else}
		<ul>
			{#each $messages as message (message.id)}
				<MessageRow {chat} {message} />
			{/each}
		</ul>
	{/if}
{/if}

<form onsubmit={createMessage}>
	<input
		data-testid="new-message-text"
		placeholder="Message"
		bind:value={newMessageText}
	/>
	<button data-testid="create-message" disabled={newMessageText.length === 0}>
		Send
	</button>
</form>
