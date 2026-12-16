# graphql

Shows the **invalidate** pattern (TanStack Query's `invalidateQueries`) with
GraphQL as the read and write API: any event of a handle runs that handle's
GraphQL query again. Absorbs the former `graphql-live` branch, whose
subscriptions sent whole values.

- **Schema:** `crates/projects-graphql` (async-graphql 7), a query per
  read and a mutation per write, each mutation returning what it wrote. No
  subscriptions: the base's Tauri events say when to read again. The crate
  exports `schema.graphql`; a test fails when it is stale.
- **Transport:** one Tauri command, `graphql(request)`, which replaces all
  of the base's commands. urql (`@urql/core` 6, no cache exchange) reaches
  it through one exchange (`ui/src/lib/tauri-exchange.ts`).
- **Types:** each feature's `commands.ts` holds its GraphQL documents,
  typed by graphql-codegen from the schema (`ui/src/lib/gql/`, committed;
  `just codegen` redoes it), and exposes the same functions the base's
  commands do. The stores are `runes-invalidate`'s, unchanged: plain classes
  with a `$state` field per read, loaded again on any event, one load at a
  time.
- **Glue:** 221 lines of schema, 14 in Tauri, 32 + 22 for the
  client and exchange, 33 + 128 for the documents.

The e2e spec passes (8 of 8 steps, three runs in a row).

## Derived state

As on `runes-invalidate`: getters on the stores (`taskCount`,
`totalTasks`), and a `$derived` in the home page for the greeting. A
GraphQL selection could compute counts in Rust (a `taskCount` field), but
then the projects list would have to be read again on every task event of
every project, which the per-handle events do not say.

## What is awkward

- GraphQL ids are plain strings: `commands.ts` casts them back to the
  branded `ProjectId` and `TaskId`.
- urql adds little: with every read loaded again whole on its event,
  there is nothing for its cache to do, so it is a typed request runner.
- Every change costs a full query of the affected read.
- Events are assumed not to be lost.
