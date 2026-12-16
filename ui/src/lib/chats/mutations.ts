import type { QueryClient } from '@tanstack/svelte-query';

import { readAgain } from '$lib/read-again';

import { chatCommands } from './commands';
import { applyChatEvent } from './events';
import { chatKeys } from './queries';
import type { ChatId, MessageId } from './types';

// Each resolves once what it wrote is in the cache, so it shows when it
// returns: a chat write once the list has been read again (an
// invalidation resolves after the active queries under that key refetch),
// a message write once its event has been applied.

export async function createChat(client: QueryClient, name: string) {
	const chat = await chatCommands.createChat(name);
	await readAgain(client, chatKeys.list());
	return chat.id;
}

export async function joinChat(client: QueryClient, chatId: ChatId) {
	await chatCommands.joinChat(chatId);
	await readAgain(client, chatKeys.list());
}

export async function leaveChat(client: QueryClient, chatId: ChatId) {
	await chatCommands.leaveChat(chatId);
	await readAgain(client, chatKeys.list());
}

export async function renameChat(
	client: QueryClient,
	chatId: ChatId,
	name: string,
) {
	await chatCommands.renameChat(chatId, name);
	await readAgain(client, chatKeys.list());
}

export async function createMessage(
	client: QueryClient,
	chatId: ChatId,
	text: string,
) {
	const message = await chatCommands.createMessage(chatId, text);
	await applyChatEvent(client, chatId, { type: 'messageCreated', message });
}

export async function editMessage(
	client: QueryClient,
	chatId: ChatId,
	messageId: MessageId,
	text: string,
) {
	const message = await chatCommands.editMessage(chatId, messageId, text);
	await applyChatEvent(client, chatId, { type: 'messageEdited', message });
}

export async function deleteMessage(
	client: QueryClient,
	chatId: ChatId,
	messageId: MessageId,
) {
	const deleted = await chatCommands.deleteMessage(chatId, messageId);
	await applyChatEvent(client, chatId, {
		type: 'messageDeleted',
		chatId,
		messageId: deleted,
	});
}
