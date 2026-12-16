<script lang="ts">
	import type { ChatStore } from '$lib/chats/store.svelte';
	import { fromSignalium } from '$lib/signalium.svelte';

	import MessageRow from './MessageRow.svelte';

	let { chat }: { chat: ChatStore } = $props();
	const messageWindow = $derived(fromSignalium(() => chat.window().value));
	const messages = $derived(fromSignalium(() => chat.messages().value));
	const error = $derived(fromSignalium(() => chat.window().error));
	const loadingOlder = $derived(fromSignalium(() => chat.loadOlder.isPending));
	const creating = $derived(fromSignalium(() => chat.createMessage.isPending));

	let newMessageText = $state('');

	async function createMessage(event: SubmitEvent) {
		event.preventDefault();
		const text = newMessageText;
		newMessageText = '';
		await chat.createMessage.run(text);
	}
</script>

{#if error.current !== undefined}
	<p role="alert">{String(error.current)}</p>
{:else if messages.current === undefined}
	<p>Loading…</p>
{:else}
	{#if messageWindow.current && messageWindow.current.from !== null}
		<button
			data-testid="load-older"
			disabled={loadingOlder.current}
			onclick={() => chat.loadOlder.run()}
		>
			Load older
		</button>
	{/if}
	{#if messages.current.length === 0}
		<p data-testid="no-messages">No messages yet</p>
	{:else}
		<ul>
			{#each messages.current as message (message.id)}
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
	<button
		data-testid="create-message"
		disabled={newMessageText.length === 0 || creating.current}
	>
		Send
	</button>
</form>
