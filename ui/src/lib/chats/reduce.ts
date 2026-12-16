import type { ChatSummary } from './types';

/** Most recent activity first; chats without messages last, in the order
 * they came. */
export function byActivity(chats: ChatSummary[]): ChatSummary[] {
	const activity = (chat: ChatSummary) => chat.lastMessage?.sortKey ?? '';
	return chats.toSorted((a, b) => descending(activity(a), activity(b)));
}

function descending(a: string, b: string): number {
	return a < b ? 1 : a > b ? -1 : 0;
}
