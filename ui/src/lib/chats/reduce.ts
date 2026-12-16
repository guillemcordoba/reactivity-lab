import type { InfiniteData } from '@tanstack/svelte-query';

import type {
	ChatSummary,
	MessageId,
	MessageRef,
	MessageRefsPage,
	SortKey,
} from './types';

export type MessagePages = InfiniteData<MessageRefsPage, SortKey | null>;

/** Most recent activity first; chats without messages last, in the order
 * they came. */
export function byActivity(chats: ChatSummary[]): ChatSummary[] {
	const activity = (chat: ChatSummary) => chat.lastMessage?.sortKey ?? '';
	return chats.toSorted((a, b) => descending(activity(a), activity(b)));
}

/** The order the backend gives messages in, oldest first. */
export function bySortKey(a: MessageRef, b: MessageRef): number {
	return -descending(a.sortKey, b.sortKey);
}

/** Appends a ref to the page whose range covers its sort key. One older than
 * everything loaded, or already in that page, changes nothing. */
export function placeRef(data: MessagePages, ref: MessageRef): MessagePages {
	const key = ref.sortKey;
	const i = data.pages.findIndex(
		page =>
			(page.from === null || key >= page.from) &&
			(page.to === null || key < page.to),
	);
	if (i === -1 || data.pages[i].refs.some(({ id }) => id === ref.id))
		return data;
	const pages = data.pages.slice();
	pages[i] = { ...pages[i], refs: [...pages[i].refs, ref] };
	return { ...data, pages };
}

export function removeRef(data: MessagePages, id: MessageId): MessagePages {
	return {
		...data,
		pages: data.pages.map(page => ({
			...page,
			refs: page.refs.filter(ref => ref.id !== id),
		})),
	};
}

function descending(a: string, b: string): number {
	return a < b ? 1 : a > b ? -1 : 0;
}
