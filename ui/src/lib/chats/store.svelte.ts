import { createContext } from 'svelte';

import { chatCommands, MESSAGES_PER_PAGE } from './commands';
import { byActivity, reduceChats, reduceMessages } from './reduce';
import type {
	ChatEvent,
	ChatId,
	ChatSummary,
	ChatsEvent,
	Message,
	MessageId,
} from './types';

/** The chats this node is in. Mirrors the node's chat methods. Fetched
 * once, when created: only its own writes reach it. */
export class ChatsStore {
	/** `undefined` until loaded. */
	chats = $state<ChatSummary[]>();
	#stores = new Map<ChatId, ChatStore>();

	constructor() {
		this.load();
	}

	async load() {
		this.chats = await chatCommands.chats();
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

	patch(event: ChatsEvent) {
		this.chats = reduceChats(this.chats ?? [], event);
	}

	async createChat(name: string): Promise<ChatId> {
		const chat = await chatCommands.createChat(name);
		this.patch({ type: 'chatUpserted', chat });
		return chat.id;
	}

	async joinChat(chatId: ChatId) {
		const chat = await chatCommands.joinChat(chatId);
		this.patch({ type: 'chatUpserted', chat });
	}

	async leaveChat(chatId: ChatId) {
		const left = await chatCommands.leaveChat(chatId);
		this.patch({ type: 'chatRemoved', chatId: left });
		this.#stores.delete(left);
	}
}

/** One chat this node is in. Mirrors `ChatHandle`. Holds a window of its
 * messages: the newest page, and the older pages loaded since. Fetched
 * once, when created: only its own writes reach it. */
export class ChatStore {
	readonly id: ChatId;
	/** Whether older messages than the window's may exist. */
	hasOlder = $state(false);
	#newestFirst = $state<Message[]>();
	#chats: ChatsStore;

	constructor(id: ChatId, chats: ChatsStore) {
		this.id = id;
		this.#chats = chats;
		this.load();
	}

	async load() {
		const page = await chatCommands.messages(this.id, null);
		this.#newestFirst = page;
		this.hasOlder = page.length === MESSAGES_PER_PAGE;
	}

	async loadOlder() {
		const oldest = this.#newestFirst?.at(-1);
		if (oldest === undefined) return;
		const page = await chatCommands.messages(this.id, oldest.id);
		this.#newestFirst = [...(this.#newestFirst ?? []), ...page];
		this.hasOlder = page.length === MESSAGES_PER_PAGE;
	}

	/** The window oldest first, the way the chat shows it; `undefined` until
	 * loaded. */
	get messages() {
		return this.#newestFirst?.toReversed();
	}

	#apply(event: ChatEvent) {
		this.#newestFirst = reduceMessages(
			this.#newestFirst ?? [],
			event,
			!this.hasOlder,
		);
	}

	async rename(name: string) {
		const chat = await chatCommands.renameChat(this.id, name);
		this.#chats.patch({ type: 'chatUpserted', chat });
	}

	// A message write changes the chat's last message, which only the chats
	// list knows how to find again.
	async createMessage(text: string) {
		const message = await chatCommands.createMessage(this.id, text);
		this.#apply({ type: 'messageCreated', message });
		await this.#chats.load();
	}

	async editMessage(messageId: MessageId, text: string) {
		const message = await chatCommands.editMessage(this.id, messageId, text);
		this.#apply({ type: 'messageEdited', message });
		await this.#chats.load();
	}

	async deleteMessage(messageId: MessageId) {
		const deleted = await chatCommands.deleteMessage(this.id, messageId);
		this.#apply({
			type: 'messageDeleted',
			chatId: this.id,
			messageId: deleted,
		});
		await this.#chats.load();
	}
}

export const [getChatsStore, setChatsStore] = createContext<ChatsStore>();
