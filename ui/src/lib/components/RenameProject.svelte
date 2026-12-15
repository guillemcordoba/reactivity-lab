<script lang="ts">
	import { appStore } from '$lib/store';
	import type { ProjectId } from '$lib/types';

	let { projectId, name }: { projectId: ProjectId; name: string } = $props();

	let draft = $state<string>();

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (draft === undefined) return;
		const newName = draft;
		draft = undefined;
		await appStore.renameProject(projectId, newName);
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
