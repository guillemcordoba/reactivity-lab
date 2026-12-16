# tanstack-db

Shows the **patch** pattern (TanStack Query's `setQueryData`) with TanStack
DB 1.0.0-rc.1.8 (`@tanstack/db`, `@tanstack/svelte-db`): each read is a
collection, and events become its sync writes.

- **Collections:** `tauriCollectionOptions` (`ui/src/lib/tauri-collection.ts`,
  113 lines) is a collection options creator, TanStack DB's documented way
  to give a collection its own sync. While the collection syncs, it
  `listen`s to the handle's Tauri event and, once listening, loads: a load
  is a snapshot write, and each event after it one sync write (an insert,
  update or delete by key). An event before the first load finished loads
  again, and loads run one at a time.
- **Stores:** plain classes holding collections: `myProfile` (one row or
  none), `projects`, and per project `tasks`.
- **Writes:** write what the command returned through the collection's
  `utils.apply`, as a sync write, before resolving. No optimistic
  mutations.
- **Components** read with `useLiveQuery`, as documented. It only runs
  while a component initialises, so a list row's count is read in a small
  `TaskCount` component.
- **Listening:** TanStack DB's own lifecycle: a collection syncs while a
  live query reads it, and stops after its `gcTime` (5 minutes by
  default) with nothing reading it.
- **Glue:** 34 lines for the profiles store, 133 for the projects
  stores, 18 for `TaskCount`. Nothing in Rust of its own.

The e2e spec passes (8 of 8 steps, three runs in a row).

## Derived state

- **In a store:** `taskCount` is a live query collection over the
  project's tasks, `groupBy` the project and `count(task.id)`. A component
  reads `data[0]?.count ?? 0`: aggregates need a `groupBy`, so there is no
  row at all while a project has no tasks.
- **Across the projects' stores:** `allTasks(q, projectIds)` on
  `ProjectsStore` builds a `unionAll` over every listed project's tasks
  collection, and the projects list counts its rows. The set of
  collections changes with the list, so the component passes the list to
  `useLiveQuery` as a dependency and the query is built again whenever
  it changes.
- **Across features:** the home page's greeting is a `$derived` over two
  `useLiveQuery` results.

## What is awkward

- The total over a changing set of collections: a live query's sources
  are fixed when it is built, so it is rebuilt on every list change, with
  generated aliases (`project0`, `project1`, ...).
- Collections are ordered by key unless given `compare`; task ids are
  random, so the options creator keeps the order rows arrived in.
- Inserting a row a collection already has is an error, so a sync write
  checks `collection.has(key)` to choose insert or update.
- `useLiveQuery` is component-only: per-row reads need a component each.
- Events are assumed not to be lost.
