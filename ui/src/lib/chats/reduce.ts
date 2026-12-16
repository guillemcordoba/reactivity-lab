import type { ChatEvent, ChatSummary, ChatsEvent, Message } from './types';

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
 * A created message older than the window's oldest is left out unless the
 * window reaches the chat's first message: loading older messages is
 * anchored to the oldest one held, so holding it would skip the messages
 * between it and the rest of the window. */
export function reduceMessages(
	newestFirst: Message[],
	event: ChatEvent,
	reachesFirst: boolean,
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
			const oldest = newestFirst.at(-1);
			if (
				!reachesFirst &&
				oldest !== undefined &&
				message.sortKey < oldest.sortKey
			)
				return newestFirst;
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
