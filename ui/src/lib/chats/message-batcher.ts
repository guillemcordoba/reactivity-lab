import { AsyncBatcher } from '@tanstack/svelte-pacer/async-batcher';

import { chatCommands } from './commands';
import type { Message, MessageId } from './types';

// The pattern of TanStack Query's Svelte batching example: each read queues
// its id and a deferred, and the batcher sends every id queued in one tick
// as one `get_messages` call.

interface MessageRequest {
	deferred: PromiseWithResolvers<Message | null>;
	id: MessageId;
}

async function messagesById(ids: MessageId[]) {
	const messages = await chatCommands.getMessages(ids);
	return new Map(messages.map(message => [message.id, message]));
}

const messageBatcher = new AsyncBatcher<MessageRequest>(
	requests => messagesById([...new Set(requests.map(({ id }) => id))]),
	{
		wait: 0,
		onSuccess: (messagesById, requests) => {
			for (const { deferred, id } of requests)
				deferred.resolve(messagesById.get(id) ?? null);
		},
		onError: (error, requests) => {
			for (const { deferred } of requests) deferred.reject(error);
		},
	},
);

/** One message, read together with every other asked for in the same tick;
 * `null` if it is missing or deleted. */
export function getMessage(id: MessageId): Promise<Message | null> {
	const deferred = Promise.withResolvers<Message | null>();
	messageBatcher.addItem({ deferred, id });
	return deferred.promise;
}
