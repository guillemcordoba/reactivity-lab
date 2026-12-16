import { infiniteQueryOptions, queryOptions } from '@tanstack/svelte-query';

import { chatCommands, MESSAGES_PER_PAGE } from './commands';
import { chatEventsListening, followChat } from './events';
import { byActivity } from './reduce';
import type { ChatId, MessagesPage, SortKey } from './types';

export const chatKeys = {
	all: ['chats'] as const,
	list: () => [...chatKeys.all, 'list'] as const,
	messages: (id: ChatId) => [...chatKeys.all, id, 'messages'] as const,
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

/** A chat's messages, a newest-first page at a time, each page anchored to
 * the oldest message of the one before. `select` turns the pages into the
 * order the chat shows them, oldest first. */
export const messagesQuery = (id: ChatId) =>
	infiniteQueryOptions({
		queryKey: chatKeys.messages(id),
		queryFn: async ({ pageParam }): Promise<MessagesPage> => {
			await followChat(id);
			return chatCommands.messages(id, {
				to: pageParam,
				limit: MESSAGES_PER_PAGE,
			});
		},
		initialPageParam: null as SortKey | null,
		// The next page ends where this one starts.
		getNextPageParam: page => page.from ?? undefined,
		select: data => data.pages.flatMap(page => page.messages).toReversed(),
	});
