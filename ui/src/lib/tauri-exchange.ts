import { invoke } from '@tauri-apps/api/core';
import { type ExecutionResult, subscriptionExchange } from '@urql/core';

/** Carries every operation over Tauri IPC instead of HTTP: one `graphql`
 * command per query or mutation. */
export const tauriExchange = subscriptionExchange({
	enableAllOperations: true,
	forwardSubscription: request => ({
		subscribe(sink) {
			let cancelled = false;
			invoke<ExecutionResult>('graphql', { request }).then(
				result => {
					if (cancelled) return;
					sink.next(result);
					sink.complete();
				},
				error => cancelled || sink.error(error),
			);
			return { unsubscribe: () => (cancelled = true) };
		},
	}),
});
