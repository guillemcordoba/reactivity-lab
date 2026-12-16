import { reactive, task } from 'signalium';
import { createContext } from 'svelte';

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
			this.chats.apply({ type: 'chatUpserted', chat });
			return chat.id;
		},
		{ throwIfRunning: true },
	);

	readonly joinChat = task(
		async (chatId: ChatId) => {
			const chat = await chatCommands.joinChat(chatId);
			this.chats.apply({ type: 'chatUpserted', chat });
		},
		{ throwIfRunning: true },
	);

	readonly leaveChat = task(
		async (chatId: ChatId) => {
			const left = await chatCommands.leaveChat(chatId);
			this.chats.apply({ type: 'chatRemoved', chatId: left });
			this.#stores.delete(left);
		},
		{ throwIfRunning: true },
	);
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

// Out here, not inline in `loadOlder`: Signalium's async transform wraps a
// function created inside a task in a `callback`, which throws once the task
// has awaited (it must be used within a reactive function).
function withOlderPage(page: MessagesPage) {
	return (window: MessageWindow): MessageWindow => ({
		newestFirst: [...window.newestFirst, ...page.messages],
		from: page.from,
	});
}

/** One chat this node is in. Mirrors `ChatHandle`. */
export class ChatStore {
	readonly id: ChatId;
	/** The newest page, and each older page loaded since. Events are reduced
	 * into it while watched. */
	readonly window;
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
	}

	/** The window oldest first, the way the chat shows it. */
	readonly messages = reactive(async () =>
		(await this.window()).newestFirst.toReversed(),
	);

	/** Appends the page that ends where the window starts. Events reduced in
	 * while it reads are kept: the page is appended to the window as it is
	 * then. */
	readonly loadOlder = task(
		async () => {
			const { from } = await this.window();
			if (from === null) return;
			const page = await chatCommands.messages(this.id, {
				to: from,
				limit: MESSAGES_PER_PAGE,
			});
			this.window.update(withOlderPage(page));
		},
		{ throwIfRunning: true },
	);

	readonly rename = task(
		async (name: string) => {
			const chat = await chatCommands.renameChat(this.id, name);
			this.#chats.chats.apply({ type: 'chatUpserted', chat });
		},
		{ throwIfRunning: true },
	);

	readonly createMessage = task(
		async (text: string) => {
			const message = await chatCommands.createMessage(this.id, text);
			this.window.apply({ type: 'messageCreated', message });
		},
		{ throwIfRunning: true },
	);

	/** Per row, so several can run at once: a plain method, not a task. */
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
