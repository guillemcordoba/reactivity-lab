import type { QueryClient } from '@tanstack/svelte-query';

import { readAgain } from '$lib/read-again';

import { chatCommands } from './commands';
import { chatKeys, messageKeys } from './queries';
import { type MessagePages, placeRef, removeRef } from './reduce';
import type { ChatEvent, ChatId } from './types';

let client: QueryClient | undefined;
const followed = new Map<ChatId, Promise<() => void>>();

let markListening: () => void;
/** Resolves once the chats handle's events reach the cache. */
export const chatEventsListening = new Promise<void>(
	resolve => (markListening = resolve),
);

/** Wired once, from the app's layout: any event of the chats handle
 * invalidates the list, and membership is followed: a chat joined is
 * followed, a chat left is unfollowed and its queries removed. Returns the
 * unlisten. */
export function listenToChatEvents(queryClient: QueryClient) {
	client = queryClient;
	const listening = chatCommands.listenToChats(event => {
		readAgain(queryClient, chatKeys.list());
		if (event.type === 'chatUpserted') followChat(event.chat.id);
		else unfollowChat(event.chatId);
	});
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
	// Its messages' queries are left to garbage collection: they are not
	// keyed under the chat.
	client?.removeQueries({ queryKey: chatKeys.pages(chatId) });
}

/** A created message's ref goes to the page whose range covers it, and its
 * row reads the message; an edit reads that one message again; a delete
 * drops its ref and its query. No page is read again: that would read every
 * loaded page, one after the other. Resolves once the cache holds the
 * change. */
export async function applyChatEvent(
	queryClient: QueryClient,
	chatId: ChatId,
	event: ChatEvent,
) {
	switch (event.type) {
		case 'messageCreated': {
			const { id, sortKey } = event.message;
			const key = chatKeys.pages(chatId);
			const data = queryClient.getQueryData<MessagePages>(key);
			if (data === undefined) return readAgain(queryClient, key);
			queryClient.setQueryData(key, placeRef(data, { id, sortKey }));
			return;
		}
		case 'messageEdited':
			return readAgain(queryClient, messageKeys.one(event.message.id));
		case 'messageDeleted':
			queryClient.removeQueries({ queryKey: messageKeys.one(event.messageId) });
			return changePages(queryClient, chatId, data =>
				removeRef(data, event.messageId),
			);
	}
}

/** With no pages cached yet (an event before the first load), reads them
 * instead. */
async function changePages(
	queryClient: QueryClient,
	chatId: ChatId,
	change: (data: MessagePages) => MessagePages,
) {
	const key = chatKeys.pages(chatId);
	if (queryClient.getQueryData(key) === undefined)
		return readAgain(queryClient, key);
	queryClient.setQueryData<MessagePages>(key, data => data && change(data));
}
