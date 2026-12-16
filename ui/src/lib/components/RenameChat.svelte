<script lang="ts">
	import type { ChatStore } from '$lib/chats/store.svelte';

	let { chat, name }: { chat: ChatStore; name: string } = $props();

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const newName = draft;
		draft = undefined;
		await chat.rename.run(newName);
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
