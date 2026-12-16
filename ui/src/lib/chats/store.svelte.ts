import { createContext } from 'svelte';

import { chatCommands, MESSAGES_PER_PAGE } from './commands';
import { byActivity } from './reduce';
import type { ChatId, ChatSummary, Message, MessageId, SortKey } from './types';

/** Runs `read` one at a time: asked for during a read, it reads once more
 * after it, so what it ends with is at least as new as the ask. */
function coalesced(read: () => Promise<void>): () => Promise<void> {
	let loading: Promise<void> | undefined;
	let loadAgain = false;
	return () => {
		if (loading) {
			loadAgain = true;
			return loading;
		}
		loading = (async () => {
			try {
				do {
					loadAgain = false;
					await read();
				} while (loadAgain);
			} finally {
				loading = undefined;
			}
		})();
		return loading;
	};
}

/** The chats this node is in. Mirrors the node's chat methods. Listens for
 * as long as the app lives, and loads again on any event. */
export class ChatsStore {
	/** `undefined` until loaded. */
	chats = $state<ChatSummary[]>();
	#stores = new Map<ChatId, ChatStore>();

	constructor() {
		chatCommands.listenToChats(() => this.load()).then(() => this.load());
	}

	load = coalesced(async () => this.#keep(await chatCommands.chats()));

	/** Chats no longer listed were left: their stores stop listening. */
	#keep(chats: ChatSummary[]) {
		this.chats = chats;
		for (const [id, store] of this.#stores) {
			if (chats.some(chat => chat.id === id)) continue;
			store.stopListening();
			this.#stores.delete(id);
		}
	}

	/** `undefined` until loaded. */
	get byActivity() {
		return this.chats && byActivity(this.chats);
	}

	/** The same store for the same id, until this node leaves the chat. */
	chat(chatId: ChatId): ChatStore {
		let store = this.#stores.get(chatId);
		if (store === undefined) {
			store = new ChatStore(chatId, this);
			this.#stores.set(chatId, store);
		}
		return store;
	}

	async createChat(name: string): Promise<ChatId> {
		const chat = await chatCommands.createChat(name);
		await this.load();
		return chat.id;
	}

	async joinChat(chatId: ChatId) {
		await chatCommands.joinChat(chatId);
		await this.load();
	}

	async leaveChat(chatId: ChatId) {
		await chatCommands.leaveChat(chatId);
		await this.load();
	}
}

/** One chat this node is in. Mirrors `ChatHandle`. Holds the newest
 * `windowSize` messages: a page to start with, and a page more each time
 * older ones are loaded. Listens from its creation until this node leaves
 * the chat, and loads the whole window again on any of its events. */
export class ChatStore {
	readonly id: ChatId;
	/** `undefined` until loaded. */
	#newestFirst = $state<Message[]>();
	#windowSize = $state(MESSAGES_PER_PAGE);
	/** Where the window starts, `null` once it holds the chat's first
	 * message. */
	#from = $state<SortKey | null>(null);
	#chats: ChatsStore;
	#listening: Promise<() => void>;

	constructor(id: ChatId, chats: ChatsStore) {
		this.id = id;
		this.#chats = chats;
		this.#listening = chatCommands.listenToChat(id, () => this.load());
		this.#listening.then(() => this.load());
	}

	load = coalesced(async () => {
		const page = await chatCommands.messages(this.id, {
			limit: this.#windowSize,
		});
		this.#newestFirst = page.messages;
		this.#from = page.from;
	});

	/** The window oldest first, the way the chat shows it; `undefined` until
	 * loaded. */
	get messages() {
		return this.#newestFirst?.toReversed();
	}

	/** Whether older messages than the window's may exist: the read did not
	 * reach the chat's first message. */
	get hasOlder() {
		return this.#from !== null;
	}

	// The same read as for an event, of a window a page larger, rather than
	// the page before the oldest message held: one read keeps the window
	// whole, where appending a page could race an event's reload.
	async loadOlder() {
		this.#windowSize += MESSAGES_PER_PAGE;
		await this.load();
	}

	async rename(name: string) {
		await chatCommands.renameChat(this.id, name);
		await this.#chats.load();
	}

	async createMessage(text: string) {
		await chatCommands.createMessage(this.id, text);
		await this.load();
	}

	async editMessage(messageId: MessageId, text: string) {
		await chatCommands.editMessage(this.id, messageId, text);
		await this.load();
	}

	async deleteMessage(messageId: MessageId) {
		await chatCommands.deleteMessage(this.id, messageId);
		await this.load();
	}

	stopListening() {
		this.#listening.then(unlisten => unlisten());
	}
}

export const [getChatsStore, setChatsStore] = createContext<ChatsStore>();
