import type { InfiniteData, QueryClient } from '@tanstack/svelte-query';

import { readAgain } from '$lib/read-again';

import { chatCommands } from './commands';
import { chatKeys } from './queries';
import { reduceChats, reduceMessagePages } from './reduce';
import type {
	ChatEvent,
	ChatId,
	ChatSummary,
	ChatsEvent,
	MessagesPage,
	SortKey,
} from './types';

let client: QueryClient | undefined;
const followed = new Map<ChatId, Promise<() => void>>();

let markListening: () => void;
/** Resolves once the chats handle's events reach the cache. */
export const chatEventsListening = new Promise<void>(
	resolve => (markListening = resolve),
);

/** Reduces a chats event into the cached list; with nothing cached yet (an
 * event before the first load), invalidates it instead. A chat left is
 * unfollowed and its messages removed. */
export function applyChatsEvent(queryClient: QueryClient, event: ChatsEvent) {
	const key = chatKeys.list();
	if (queryClient.getQueryData(key) === undefined) readAgain(queryClient, key);
	else
		queryClient.setQueryData<ChatSummary[]>(key, chats =>
			chats ? reduceChats(chats, event) : chats,
		);
	if (event.type === 'chatUpserted') followChat(event.chat.id);
	else unfollowChat(event.chatId);
}

/** Reduces a chat's event into its cached pages; with nothing cached yet,
 * invalidates them instead. Never invalidates once pages are cached: that
 * would read every loaded page again, one after the other. */
export function applyChatEvent(
	queryClient: QueryClient,
	chatId: ChatId,
	event: ChatEvent,
) {
	const key = chatKeys.messages(chatId);
	if (queryClient.getQueryData(key) === undefined) readAgain(queryClient, key);
	else
		queryClient.setQueryData<InfiniteData<MessagesPage, SortKey | null>>(
			key,
			data => data && { ...data, pages: reduceMessagePages(data.pages, event) },
		);
}

/** Wired once, from the app's layout: each event of the chats handle is
 * reduced into the list, and membership is followed: a chat joined is
 * followed, a chat left unfollowed. Returns the unlisten. */
export function listenToChatEvents(queryClient: QueryClient) {
	client = queryClient;
	const listening = chatCommands.listenToChats(event =>
		applyChatsEvent(queryClient, event),
	);
	listening.then(() => markListening());
	return () => {
		listening.then(unlisten => unlisten());
		for (const chatId of [...followed.keys()]) unfollowChat(chatId);
	};
}

/** Listens to one chat's events, once. Its queries await this before
 * reading, so no event falls in between. */
export function followChat(chatId: ChatId): Promise<void> {
	let listening = followed.get(chatId);
	if (listening === undefined) {
		listening = chatCommands.listenToChat(chatId, event => {
			if (client) applyChatEvent(client, chatId, event);
		});
		followed.set(chatId, listening);
	}
	return listening.then(() => {});
}

function unfollowChat(chatId: ChatId) {
	followed.get(chatId)?.then(unlisten => unlisten());
	followed.delete(chatId);
	client?.removeQueries({ queryKey: chatKeys.messages(chatId) });
}
