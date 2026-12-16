import { invoke } from '@tauri-apps/api/core';

import { listen } from '@tauri-apps/api/event';

import type {
	ChatEvent,
	ChatId,
	ChatSummary,
	ChatsEvent,
	Message,
	MessageId,
	MessageRefsPage,
	MessagesPage,
	MessagesRange,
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

	/** The messages with keys in `[from, to)`, newest first, and the range
	 * they cover. `to` and `limit` read the newest `limit` below `to` (or the
	 * newest of all), and settle `from`: `null` once the chat's first message
	 * is in. `from` and `limit` read forwards; neither limit nor `to` nor
	 * `from` reads all. */
	messages: (
		chatId: ChatId,
		{ from = null, to = null, limit = null }: MessagesRange,
	) => invoke<MessagesPage>('messages', { chatId, from, to, limit }),
	message: (chatId: ChatId, messageId: MessageId) =>
		invoke<Message | null>('message', { chatId, messageId }),
	/** The same range as `messages`, with refs in place of the messages. */
	getMessagePage: (
		chatId: ChatId,
		{ from = null, to = null, limit = null }: MessagesRange,
	) => invoke<MessageRefsPage>('get_message_page', { chatId, from, to, limit }),
	/** The messages with these ids, in any chat this node is in; missing or
	 * deleted ones are left out. */
	getMessages: (messageIds: MessageId[]) =>
		invoke<Message[]>('get_messages', { messageIds }),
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
