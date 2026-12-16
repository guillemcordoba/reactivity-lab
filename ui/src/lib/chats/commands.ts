import { invoke } from '@tauri-apps/api/core';

import { listen } from '@tauri-apps/api/event';

import type {
	ChatEvent,
	ChatId,
	ChatSummary,
	ChatsEvent,
	Message,
	MessageId,
} from './types';

export const MESSAGES_PER_PAGE = 10;

/** The chat commands in src-tauri/src/commands.rs, typed, and the events the
 * backend forwards for the chats and chat handles. */
export const chatCommands = {
	chats: () => invoke<ChatSummary[]>('chats'),
	createChat: (name: string) => invoke<ChatSummary>('create_chat', { name }),
	joinChat: (chatId: ChatId) => invoke<ChatSummary>('join_chat', { chatId }),
	leaveChat: (chatId: ChatId) => invoke<ChatId>('leave_chat', { chatId }),
	renameChat: (chatId: ChatId, name: string) =>
		invoke<ChatSummary>('rename_chat', { chatId, name }),

	/** Newest first: up to `limit` messages sent before `before`, or the
	 * newest ones without it. */
	messages: (
		chatId: ChatId,
		before: MessageId | null,
		limit = MESSAGES_PER_PAGE,
	) => invoke<Message[]>('messages', { chatId, before, limit }),
	message: (chatId: ChatId, messageId: MessageId) =>
		invoke<Message | null>('message', { chatId, messageId }),
	createMessage: (chatId: ChatId, text: string) =>
		invoke<Message>('create_message', { chatId, text }),
	editMessage: (chatId: ChatId, messageId: MessageId, text: string) =>
		invoke<Message>('edit_message', { chatId, messageId, text }),
	deleteMessage: (chatId: ChatId, messageId: MessageId) =>
		invoke<MessageId>('delete_message', { chatId, messageId }),

	listenToChats: (handler: (event: ChatsEvent) => void) =>
		listen<ChatsEvent>('chats', ({ payload }) => handler(payload)),
	listenToChat: (chatId: ChatId, handler: (event: ChatEvent) => void) =>
		listen<ChatEvent>(`chat:${chatId}`, ({ payload }) => handler(payload)),
};
