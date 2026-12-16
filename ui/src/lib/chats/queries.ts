import { infiniteQueryOptions, queryOptions } from '@tanstack/svelte-query';

import { chatCommands, MESSAGES_PER_PAGE } from './commands';
import { chatEventsListening, followChat } from './events';
import { type MessagePages, byActivity, bySortKey } from './reduce';
import { getMessage } from './message-batcher';
import type { ChatId, MessageId, SortKey } from './types';

export const chatKeys = {
	all: ['chats'] as const,
	list: () => [...chatKeys.all, 'list'] as const,
	pages: (id: ChatId) => [...chatKeys.all, id, 'messages', 'pages'] as const,
};

// Messages are keyed apart from the chats: a message's key never starts
// with a chat's pages' key, so no invalidation of one reaches the other by
// prefix, and a message has one entry wherever it is shown.
export const messageKeys = {
	all: ['messages'] as const,
	one: (messageId: MessageId) => [...messageKeys.all, messageId] as const,
};

/** The chats this node is in, in the order it joined them. */
export const chatsQuery = () =>
	queryOptions({
		queryKey: chatKeys.list(),
		// Reads only once events reach the cache, so none falls in between.
		queryFn: async () => {
			await chatEventsListening;
			return chatCommands.chats();
		},
	});

/** The same query, with `select` ordering the chats by latest activity. */
export const chatsByActivityQuery = () =>
	queryOptions({ ...chatsQuery(), select: byActivity });

// TanStack Query has no sort option: the order is declared here, the
// backend's own; the pages are only storage. Out here, so that `select` keeps
// one reference and only runs again when the pages change.
const sortedRefs = (data: MessagePages) =>
	data.pages.flatMap(page => page.refs).toSorted(bySortKey);

/** Which messages a chat has, a page at a time: the backend's
 * `MessageRefsPage`s, each read up to where the last one starts, so they
 * tile the chat. A page holds its range and its messages' refs; what each
 * message says is its own query. `select` turns the pages into the order
 * the chat shows them, oldest first. */
export const messagePagesQuery = (id: ChatId) =>
	infiniteQueryOptions({
		queryKey: chatKeys.pages(id),
		queryFn: async ({ pageParam }) => {
			await followChat(id);
			return chatCommands.getMessagePage(id, {
				to: pageParam,
				limit: MESSAGES_PER_PAGE,
			});
		},
		initialPageParam: null as SortKey | null,
		// The next page ends where this one starts.
		getNextPageParam: page => page.from ?? undefined,
		select: sortedRefs,
	});

/** One message as this node has it now, `null` once deleted. Rows read
 * these one by one; the reads of a tick go out as one `get_messages` call. */
export const messageQuery = (messageId: MessageId) =>
	queryOptions({
		queryKey: messageKeys.one(messageId),
		queryFn: () => getMessage(messageId),
	});
