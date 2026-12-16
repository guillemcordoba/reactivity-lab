import type { QueryClient } from '@tanstack/svelte-query';

import { chatCommands } from './commands';
import { applyChatEvent, applyChatsEvent } from './events';
import type { ChatId, MessageId } from './types';

// Each sets what its command returned into the cache, as the event it will
// become, before resolving, so what it wrote shows when it returns.

export async function createChat(client: QueryClient, name: string) {
	const chat = await chatCommands.createChat(name);
	applyChatsEvent(client, { type: 'chatUpserted', chat });
	return chat.id;
}

export async function joinChat(client: QueryClient, chatId: ChatId) {
	const chat = await chatCommands.joinChat(chatId);
	applyChatsEvent(client, { type: 'chatUpserted', chat });
}

export async function leaveChat(client: QueryClient, chatId: ChatId) {
	const left = await chatCommands.leaveChat(chatId);
	applyChatsEvent(client, { type: 'chatRemoved', chatId: left });
}

export async function renameChat(
	client: QueryClient,
	chatId: ChatId,
	name: string,
) {
	const chat = await chatCommands.renameChat(chatId, name);
	applyChatsEvent(client, { type: 'chatUpserted', chat });
}

export async function createMessage(
	client: QueryClient,
	chatId: ChatId,
	text: string,
) {
	const message = await chatCommands.createMessage(chatId, text);
	applyChatEvent(client, chatId, { type: 'messageCreated', message });
}

export async function editMessage(
	client: QueryClient,
	chatId: ChatId,
	messageId: MessageId,
	text: string,
) {
	const message = await chatCommands.editMessage(chatId, messageId, text);
	applyChatEvent(client, chatId, { type: 'messageEdited', message });
}

export async function deleteMessage(
	client: QueryClient,
	chatId: ChatId,
	messageId: MessageId,
) {
	const deleted = await chatCommands.deleteMessage(chatId, messageId);
	applyChatEvent(client, chatId, {
		type: 'messageDeleted',
		chatId,
		messageId: deleted,
	});
}
