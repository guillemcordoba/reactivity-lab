import { createContext } from 'svelte';
import { type Readable, derived, get } from 'svelte/store';

import { loadAndListen } from '$lib/load-and-listen';

import { chatCommands, MESSAGES_PER_PAGE } from './commands';
import { byActivity, reduceChats, reduceMessages } from './reduce';
import type {
	ChatEvent,
	ChatId,
	ChatSummary,
	ChatsEvent,
	Message,
	MessageId,
	MessagesPage,
	SortKey,
} from './types';

/** The chats this node is in. Mirrors the node's chat methods. */
export class ChatsStore {
	readonly chats = loadAndListen<ChatSummary[], ChatsEvent>({
		load: chatCommands.chats,
		listen: chatCommands.listenToChats,
		reduce: reduceChats,
	});
	/** `undefined` until loaded. */
	readonly byActivity: Readable<ChatSummary[] | undefined> = derived(
		this.chats,
		chats => chats && byActivity(chats),
	);
	#stores = new Map<ChatId, ChatStore>();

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
		this.chats.apply({ type: 'chatUpserted', chat });
		return chat.id;
	}

	async joinChat(chatId: ChatId) {
		const chat = await chatCommands.joinChat(chatId);
		this.chats.apply({ type: 'chatUpserted', chat });
	}

	async leaveChat(chatId: ChatId) {
		const left = await chatCommands.leaveChat(chatId);
		this.chats.apply({ type: 'chatRemoved', chatId: left });
		this.#stores.delete(left);
	}
}

/** The newest messages of a chat, newest first, and where they start:
 * `null` once they reach the chat's first message. */
interface MessageWindow {
	newestFirst: Message[];
	from: SortKey | null;
}

function windowOf({ messages, from }: MessagesPage): MessageWindow {
	return { newestFirst: messages, from };
}

/** One chat this node is in. Mirrors `ChatHandle`. */
export class ChatStore {
	readonly id: ChatId;
	/** The newest page, and each older page loaded since. Events are reduced
	 * into it while subscribed. `undefined` until loaded. */
	readonly window;
	/** The window oldest first, the way the chat shows it. */
	readonly messages: Readable<Message[] | undefined>;
	#chats: ChatsStore;

	constructor(id: ChatId, chats: ChatsStore) {
		this.id = id;
		this.#chats = chats;
		this.window = loadAndListen<MessageWindow, ChatEvent>({
			load: async () =>
				windowOf(await chatCommands.messages(id, { limit: MESSAGES_PER_PAGE })),
			listen: on => chatCommands.listenToChat(id, on),
			reduce: ({ newestFirst, from }, event) => ({
				newestFirst: reduceMessages(newestFirst, event, from),
				from,
			}),
		});
		this.messages = derived(this.window, window =>
			window?.newestFirst.toReversed(),
		);
	}

	/** Appends the page that ends where the window starts. Events reduced in
	 * while it reads are kept: the page is appended to the window as it is
	 * then. */
	async loadOlder() {
		const from = get(this.window)?.from;
		if (from === undefined || from === null) return;
		const page = await chatCommands.messages(this.id, {
			to: from,
			limit: MESSAGES_PER_PAGE,
		});
		this.window.update(window => ({
			newestFirst: [...window.newestFirst, ...page.messages],
			from: page.from,
		}));
	}

	async rename(name: string) {
		const chat = await chatCommands.renameChat(this.id, name);
		this.#chats.chats.apply({ type: 'chatUpserted', chat });
	}

	async createMessage(text: string) {
		const message = await chatCommands.createMessage(this.id, text);
		this.window.apply({ type: 'messageCreated', message });
	}

	async editMessage(messageId: MessageId, text: string) {
		const message = await chatCommands.editMessage(this.id, messageId, text);
		this.window.apply({ type: 'messageEdited', message });
	}

	async deleteMessage(messageId: MessageId) {
		const deleted = await chatCommands.deleteMessage(this.id, messageId);
		this.window.apply({
			type: 'messageDeleted',
			chatId: this.id,
			messageId: deleted,
		});
	}
}

export const [getChatsStore, setChatsStore] = createContext<ChatsStore>();
