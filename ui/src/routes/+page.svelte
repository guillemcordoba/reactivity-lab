<script lang="ts">
	import { getChatsStore } from '$lib/chats/store.svelte';
	import Chats from '$lib/components/Chats.svelte';
	import MyProfile from '$lib/components/MyProfile.svelte';
	import { count } from '$lib/count';
	import { getProfilesStore } from '$lib/profiles/store.svelte';

	const profilesStore = getProfilesStore();
	const chatsStore = getChatsStore();

	// Combines two features here, in the page: their stores never meet.
	const greeting = $derived(
		profilesStore.myProfile && chatsStore.chats
			? `${profilesStore.myProfile.name} · ${count(chatsStore.chats.length, 'chat')}`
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
