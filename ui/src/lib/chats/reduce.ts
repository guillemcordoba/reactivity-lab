import type {
	ChatEvent,
	ChatSummary,
	ChatsEvent,
	Message,
	SortKey,
} from './types';

/** Puts `item` in place of the one with its id, or at the end. */
function upsert<T extends { id: string }>(items: T[], item: T): T[] {
	return items.some(({ id }) => id === item.id)
		? items.map(other => (other.id === item.id ? item : other))
		: [...items, item];
}

/** Applying the same event twice changes nothing. */
export function reduceChats(
	chats: ChatSummary[],
	event: ChatsEvent,
): ChatSummary[] {
	return event.type === 'chatUpserted'
		? upsert(chats, event.chat)
		: chats.filter(({ id }) => id !== event.chatId);
}

/** Most recent activity first; chats without messages last, in the order
 * they came. */
export function byActivity(chats: ChatSummary[]): ChatSummary[] {
	const activity = (chat: ChatSummary) => chat.lastMessage?.sortKey ?? '';
	return chats.toSorted((a, b) => descending(activity(a), activity(b)));
}

/** A newest-first window of messages with one event applied. Applying the
 * same event twice changes nothing.
 *
 * The window covers the keys from `from` on (`null`: from the chat's first
 * message). A created message below `from` is left out: it belongs to an
 * older page, which reads it when it is loaded. */
export function reduceMessages(
	newestFirst: Message[],
	event: ChatEvent,
	from: SortKey | null,
): Message[] {
	switch (event.type) {
		case 'messageCreated':
		case 'messageEdited': {
			const { message } = event;
			if (newestFirst.some(({ id }) => id === message.id))
				return newestFirst
					.map(other => (other.id === message.id ? message : other))
					.toSorted(newestFirstOrder);
			if (event.type === 'messageEdited') return newestFirst;
			if (from !== null && message.sortKey < from) return newestFirst;
			return [...newestFirst, message].toSorted(newestFirstOrder);
		}
		case 'messageDeleted':
			return newestFirst.filter(({ id }) => id !== event.messageId);
	}
}

function newestFirstOrder(a: Message, b: Message): number {
	return descending(a.sortKey, b.sortKey);
}

function descending(a: string, b: string): number {
	return a < b ? 1 : a > b ? -1 : 0;
}
