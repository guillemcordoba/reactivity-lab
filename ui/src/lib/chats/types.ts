// Hand-written mirrors of the Rust types in crates/chat-node/src/chats.

declare const chatIdBrand: unique symbol;
declare const messageIdBrand: unique symbol;

export type ChatId = string & { [chatIdBrand]: true };
export type MessageId = string & { [messageIdBrand]: true };

export interface ChatSummary {
	id: ChatId;
	name: string;
	lastMessage: Message | null;
}

export interface Message {
	id: MessageId;
	chatId: ChatId;
	text: string;
	sortKey: SortKey;
}

export type ChatsEvent =
	| { type: 'chatUpserted'; chat: ChatSummary }
	| { type: 'chatRemoved'; chatId: ChatId };

export type ChatEvent =
	| { type: 'messageCreated'; message: Message }
	| { type: 'messageEdited'; message: Message }
	| { type: 'messageDeleted'; chatId: ChatId; messageId: MessageId };

/** Orders messages the same way on every node, and in the backend: compare
 * it as a string. */
export type SortKey = string;

/** The messages with keys in `[from, to)`, newest first: `from` inclusive,
 * `to` exclusive, `null` open. */
export interface MessagesPage {
	from: SortKey | null;
	to: SortKey | null;
	messages: Message[];
}

export interface MessagesRange {
	from?: SortKey | null;
	to?: SortKey | null;
	limit?: number | null;
}

/** Which message a page holds, and where it sorts. */
export type MessageRef = Pick<Message, 'id' | 'sortKey'>;

/** A `MessagesPage` with refs in place of its messages. */
export interface MessageRefsPage {
	from: SortKey | null;
	to: SortKey | null;
	refs: MessageRef[];
}
