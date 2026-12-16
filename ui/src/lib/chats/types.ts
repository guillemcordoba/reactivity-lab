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
	/** Orders messages the same way on every node: compare it as a string. */
	sortKey: string;
}

export type ChatsEvent =
	| { type: 'chatUpserted'; chat: ChatSummary }
	| { type: 'chatRemoved'; chatId: ChatId };

export type ChatEvent =
	| { type: 'messageCreated'; message: Message }
	| { type: 'messageEdited'; message: Message }
	| { type: 'messageDeleted'; chatId: ChatId; messageId: MessageId };
