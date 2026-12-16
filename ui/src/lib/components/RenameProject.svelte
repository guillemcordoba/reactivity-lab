<script lang="ts">
	import type { ProjectStore } from '$lib/projects/store.svelte';

	let { project, name }: { project: ProjectStore; name: string } = $props();

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const newName = draft;
		draft = undefined;
		await project.rename(newName);
	}
</script>

{#if draft === undefined}
	<button data-testid="rename-project" onclick={() => (draft = name)}>
		Rename
	</button>
{:else}
	<form onsubmit={save}>
		<input data-testid="rename-project-input" bind:value={draft} />
		<button data-testid="save-project-name">Save</button>
	</form>
{/if}
