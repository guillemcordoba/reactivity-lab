<script lang="ts">
	import { createQuery } from '@tanstack/svelte-query';

	import { chatsQuery } from '$lib/chats/queries';
	import Chats from '$lib/components/Chats.svelte';
	import MyProfile from '$lib/components/MyProfile.svelte';
	import { count } from '$lib/count';
	import { myProfileQuery } from '$lib/profiles/queries';

	const myProfile = createQuery(() => myProfileQuery());
	const chats = createQuery(() => chatsQuery());

	// Combines two features here, in the page: their queries never meet.
	const greeting = $derived(
		myProfile.data && chats.data
			? `${myProfile.data.name} · ${count(chats.data.length, 'chat')}`
			: undefined,
	);
</script>

{#if greeting !== undefined}
	<p data-testid="greeting">{greeting}</p>
{/if}

<h2>My profile</h2>
<MyProfile />

<h2>Chats</h2>
<Chats />
