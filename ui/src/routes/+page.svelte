<script lang="ts">
	import { getChatsStore } from '$lib/chats/store.svelte';
	import Chats from '$lib/components/Chats.svelte';
	import MyProfile from '$lib/components/MyProfile.svelte';
	import { count } from '$lib/count';
	import { getProfilesStore } from '$lib/profiles/store.svelte';
	import { fromSignalium } from '$lib/signalium.svelte';

	const profilesStore = getProfilesStore();
	const chatsStore = getChatsStore();
	const myProfile = fromSignalium(() => profilesStore.myProfile().value);
	const chats = fromSignalium(() => chatsStore.chats().value);

	// Combines two features here, in the page: their stores never meet.
	const greeting = $derived(
		myProfile.current && chats.current
			? `${myProfile.current.name} · ${count(chats.current.length, 'chat')}`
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
