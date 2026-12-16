import type { TypedDocumentNode } from '@graphql-typed-document-node/core';
import { type AnyVariables, Client } from '@urql/core';

import { tauriExchange } from './tauri-exchange';

/** Every read is loaded again whole when its handle's event fires, so there
 * is nothing for a cache to keep up to date. */
const client = new Client({
	// Never fetched: every operation goes over Tauri IPC.
	url: 'tauri://graphql',
	exchanges: [tauriExchange],
});

export async function query<Data, Variables extends AnyVariables>(
	document: TypedDocumentNode<Data, Variables>,
	variables: Variables,
): Promise<Data> {
	const result = await client
		.query(document, variables, { requestPolicy: 'network-only' })
		.toPromise();
	if (result.error !== undefined) throw result.error;
	return result.data as Data;
}

export async function mutate<Data, Variables extends AnyVariables>(
	document: TypedDocumentNode<Data, Variables>,
	variables: Variables,
): Promise<Data> {
	const result = await client.mutation(document, variables).toPromise();
	if (result.error !== undefined) throw result.error;
	return result.data as Data;
}
