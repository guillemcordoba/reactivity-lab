<script lang="ts">
	import { useLiveQuery } from '@tanstack/svelte-db';

	import { count as countOf } from '$lib/count';
	import type { ProjectStore } from '$lib/projects/store.svelte';

	// `useLiveQuery` only runs while a component initialises, so a list
	// row's count is read in a component of its own.
	let { project }: { project: ProjectStore } = $props();
	const countQuery = useLiveQuery(() => project.taskCount);
	const count = $derived(
		countQuery.isReady ? (countQuery.data[0]?.count ?? 0) : undefined,
	);
</script>

<span data-testid="project-row-task-count">
	{count === undefined ? '…' : countOf(count, 'task')}
</span>
