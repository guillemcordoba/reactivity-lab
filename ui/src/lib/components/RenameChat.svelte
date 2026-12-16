<script lang="ts">
	import { useQueryClient } from '@tanstack/svelte-query';

	import { renameChat } from '$lib/chats/mutations';
	import type { ChatId } from '$lib/chats/types';

	let { chatId, name }: { chatId: ChatId; name: string } = $props();
	const client = useQueryClient();

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const newName = draft;
		draft = undefined;
		await renameChat(client, chatId, newName);
	}
</script>

{#if draft === undefined}
	<button data-testid="rename-chat" onclick={() => (draft = name)}>
		Rename
	</button>
{:else}
	<form onsubmit={save}>
		<input data-testid="rename-chat-input" bind:value={draft} />
		<button data-testid="save-chat-name">Save</button>
	</form>
{/if}
