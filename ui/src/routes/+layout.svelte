<script lang="ts">
	import { QueryClient, QueryClientProvider } from '@tanstack/svelte-query';
	import { onDestroy } from 'svelte';

	import { listenToProfileEvents } from '$lib/profiles/events';
	import { listenToChatEvents } from '$lib/chats/events';

	let { children } = $props();

	// One client for the app: its cache is the only store. Its defaults are
	// pinned so that nothing refetches on its own: only events and writes do.
	const queryClient = new QueryClient({
		defaultOptions: {
			queries: {
				// Data only changes through events and writes, which say so.
				staleTime: Infinity,
				// A failed read shows its error; it is not tried again silently.
				retry: false,
				// A desktop window regaining focus says nothing about the data.
				refetchOnWindowFocus: false,
				// Reads go over IPC, not the network: a reconnect changes nothing.
				refetchOnReconnect: false,
			},
		},
	});

	// Each feature's events, wired into the cache once, for the app's life.
	const unlistenProfiles = listenToProfileEvents(queryClient);
	const unlistenChats = listenToChatEvents(queryClient);
	onDestroy(() => {
		unlistenProfiles();
		unlistenChats();
	});
</script>

<main>
	<QueryClientProvider client={queryClient}>
		{@render children()}
	</QueryClientProvider>
</main>

<style>
	:global(body) {
		margin: 0;
		font-family: system-ui, sans-serif;
	}
	main {
		display: flex;
		flex-direction: column;
		gap: 1rem;
		padding: 1rem;
		max-width: 32rem;
		margin-inline: auto;
	}
	:global(form) {
		display: flex;
		gap: 0.5rem;
	}
	:global(form input) {
		flex: 1;
	}
	:global(ul) {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		padding: 0;
		list-style: none;
	}
</style>
