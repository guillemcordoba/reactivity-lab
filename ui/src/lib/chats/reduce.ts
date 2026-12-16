import type {
	ChatEvent,
	ChatSummary,
	ChatsEvent,
	Message,
	MessageId,
	MessagesPage,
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

/** Newest-first pages of messages with one event applied. Applying the same
 * event twice changes nothing.
 *
 * A message already held is replaced where it is. A new one goes into the
 * newest page whose oldest message is older than it: the newest page, unless
 * it arrived late. One older than every page is left out unless the pages
 * reach the chat's first message (the last page has no `from`): the
 * next page is anchored to the oldest message held, so holding it would
 * skip the messages in between. */
export function reduceMessagePages(
	pages: MessagesPage[],
	event: ChatEvent,
): MessagesPage[] {
	const change = (i: number, messages: (page: Message[]) => Message[]) =>
		pages.map((page, j) =>
			j === i ? { ...page, messages: messages(page.messages) } : page,
		);
	const holding = (messageId: MessageId) =>
		pages.findIndex(page => page.messages.some(({ id }) => id === messageId));

	if (event.type === 'messageDeleted') {
		const i = holding(event.messageId);
		return i === -1
			? pages
			: change(i, page => page.filter(({ id }) => id !== event.messageId));
	}
	const { message } = event;
	const i = holding(message.id);
	if (i !== -1)
		return change(i, page =>
			page
				.map(other => (other.id === message.id ? message : other))
				.toSorted(newestFirstOrder),
		);
	if (event.type === 'messageEdited') return pages;
	const newer = pages.findIndex(page => {
		const oldest = page.messages.at(-1);
		return oldest !== undefined && oldest.sortKey < message.sortKey;
	});
	const reachesFirst = pages.at(-1)?.from === null;
	const into = newer !== -1 ? newer : reachesFirst ? pages.length - 1 : -1;
	if (into === -1) return pages;
	return change(into, page => [...page, message].toSorted(newestFirstOrder));
}

function newestFirstOrder(a: Message, b: Message): number {
	return descending(a.sortKey, b.sortKey);
}

function descending(a: string, b: string): number {
	return a < b ? 1 : a > b ? -1 : 0;
}
