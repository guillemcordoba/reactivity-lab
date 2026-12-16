import { reactive, task } from 'signalium';
import { createContext } from 'svelte';

import { loadAndListen } from '$lib/load-and-listen';

import { chatCommands, MESSAGES_PER_PAGE } from './commands';
import { byActivity } from './reduce';
import type {
	ChatEvent,
	ChatId,
	ChatSummary,
	ChatsEvent,
	Message,
	MessageId,
} from './types';

/** The chats this node is in. Mirrors the node's chat methods. */
export class ChatsStore {
	readonly chats = loadAndListen<ChatSummary[], ChatsEvent>({
		load: chatCommands.chats,
		listen: chatCommands.listenToChats,
	});
	#stores = new Map<ChatId, ChatStore>();

	/** Every `await` stays tracked: Signalium's async transform runs on this
	 * file (see `vite.config.ts`). */
	readonly byActivity = reactive(async () => byActivity(await this.chats()));

	/** The same store for the same id, until this node leaves the chat. */
	chat(chatId: ChatId): ChatStore {
		let store = this.#stores.get(chatId);
		if (store === undefined) {
			store = new ChatStore(chatId, this);
			this.#stores.set(chatId, store);
		}
		return store;
	}

	readonly createChat = task(
		async (name: string): Promise<ChatId> => {
			const chat = await chatCommands.createChat(name);
			await this.chats.reload();
			return chat.id;
		},
		{ throwIfRunning: true },
	);

	readonly joinChat = task(
		async (chatId: ChatId) => {
			await chatCommands.joinChat(chatId);
			await this.chats.reload();
		},
		{ throwIfRunning: true },
	);

	readonly leaveChat = task(
		async (chatId: ChatId) => {
			await chatCommands.leaveChat(chatId);
			await this.chats.reload();
			this.#stores.delete(chatId);
		},
		{ throwIfRunning: true },
	);
}

/** The newest messages of a chat, newest first, and whether older ones may
 * exist. */
interface MessageWindow {
	newestFirst: Message[];
	hasOlder: boolean;
}

/** One chat this node is in. Mirrors `ChatHandle`. */
export class ChatStore {
	readonly id: ChatId;
	/** The newest `#windowSize` messages: a page to start with, and a page
	 * more each time older ones are loaded. Any event reads the whole window
	 * again. */
	readonly window;
	#windowSize = MESSAGES_PER_PAGE;
	#chats: ChatsStore;

	constructor(id: ChatId, chats: ChatsStore) {
		this.id = id;
		this.#chats = chats;
		this.window = loadAndListen<MessageWindow, ChatEvent>({
			load: async () => {
				const limit = this.#windowSize;
				const page = await chatCommands.messages(id, { limit });
				return { newestFirst: page.messages, hasOlder: page.from !== null };
			},
			listen: on => chatCommands.listenToChat(id, on),
		});
	}

	/** The window oldest first, the way the chat shows it. */
	readonly messages = reactive(async () =>
		(await this.window()).newestFirst.toReversed(),
	);

	// The same read as for an event, of a window a page larger, rather than
	// the page before the oldest message held: one read keeps the window
	// whole, where appending a page could race an event's reload.
	readonly loadOlder = task(
		async () => {
			this.#windowSize += MESSAGES_PER_PAGE;
			await this.window.reload();
		},
		{ throwIfRunning: true },
	);

	readonly rename = task(
		async (name: string) => {
			await chatCommands.renameChat(this.id, name);
			await this.#chats.chats.reload();
		},
		{ throwIfRunning: true },
	);

	readonly createMessage = task(
		async (text: string) => {
			await chatCommands.createMessage(this.id, text);
			await this.window.reload();
		},
		{ throwIfRunning: true },
	);

	/** Per row, so several can run at once: a plain method, not a task. */
	async editMessage(messageId: MessageId, text: string) {
		await chatCommands.editMessage(this.id, messageId, text);
		await this.window.reload();
	}

	async deleteMessage(messageId: MessageId) {
		await chatCommands.deleteMessage(this.id, messageId);
		await this.window.reload();
	}
}

export const [getChatsStore, setChatsStore] = createContext<ChatsStore>();
