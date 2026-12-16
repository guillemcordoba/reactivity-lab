import type { QueryClient, QueryKey } from '@tanstack/svelte-query';

/** Invalidates a query, after cancelling a read of it already in flight.
 * `invalidateQueries` alone joins a first read in flight (one with no data
 * yet) instead of starting another, and that read may have happened before
 * the change that asks for this one: the change would be lost. Resolves once
 * the query has been read again, if something reads it. */
export async function readAgain(client: QueryClient, queryKey: QueryKey) {
	await client.cancelQueries({ queryKey });
	await client.invalidateQueries({ queryKey });
}
