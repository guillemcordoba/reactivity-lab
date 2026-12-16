# tanstack-db

Shows the **patch** pattern (TanStack Query's `setQueryData`) with TanStack
DB 1.0.0-rc.1.8 (`@tanstack/db`, `@tanstack/svelte-db`), normalized: one
collection per entity type, and every list and count is a query over them.

## Collections: one row per entity

| Collection | Holds | Fed by |
|---|---|---|
| `profilesStore.myProfile` | this node's profile (one row, or none) | `tauriCollectionOptions` |
| `projectsStore.projects` | every joined project, by id | `tauriCollectionOptions` |
| `projectsStore.tasks` | every task of every joined project, by task id | `tasksCollectionOptions` |

Each is created once by the app's stores through a collection options
creator, TanStack DB's documented way to give a collection its own sync.

- `tauriCollectionOptions` (`ui/src/lib/tauri-collection.ts`, 113 lines):
  while the collection syncs, it listens to one handle and, once listening,
  loads; a load is a snapshot write, each event after it one sync write.
- `tasksCollectionOptions` (`ui/src/lib/projects/tasks-collection.ts`,
  111 lines) follows membership: it listens to the projects handle and
  reads the projects, and for each joined project listens to
  `project:<id>` and then loads that project's tasks, writing them and
  deleting that project's rows that are gone. A project left is unlistened
  and its rows deleted. Each task event becomes one sync write.
- **Writes:** commands write what they returned into the right collection
  through its `utils`, as sync writes, before resolving. Creating or
  joining a project also follows it at once (`tasks.utils.follow`), and
  leaving unfollows it.

## Lists and counts are queries

| Read | Query | Where |
|---|---|---|
| a project's tasks | `from tasks where projectId = id orderBy order` | `createLiveQueryCollection` in `ProjectStore` |
| tasks per project | `from tasks groupBy projectId select count` | `createLiveQueryCollection` in `ProjectsStore` (`taskCounts`) |
| a project's count | `from taskCounts where projectId = id` | `createLiveQueryCollection` in `ProjectStore` |
| total | the `tasks` collection's row count | `useLiveQuery(projectsStore.tasks)` in the list |
| greeting | two `useLiveQuery` results | `$derived` in the home page |

The in-store queries use `createLiveQueryCollection` (core API, works
outside components) and components consume them with `useLiveQuery`. The
list reads each row's count from one `taskCounts` query, so no row needs a
component of its own any more. `ProjectStore` is thin: its id, its two
queries, its commands.

## Compared with the previous version

The previous `tanstack-db` had a collection per read: one per project's
tasks, a `groupBy` count per project, and a total built as a `unionAll`
over every project's collection, rebuilt whenever the list changed. Here
there is one tasks collection, the total needs no rebuilding, and nothing
holds the same task twice.

Compared with Relay or Graphcache, where a mutation or subscription result
needs an updater to say which lists an object joins or leaves: here no
list exists as data, so there is no list-updater code. An added task is
one row, and every query that matches it shows it.

## What is awkward

- A live query is ordered by key unless it has `orderBy`, and needs a
  field for it: the tasks sync stores an `order` on each row, the order
  it arrived in, which the project's query sorts by.
- Following membership lives in the tasks collection's sync: it is the
  one place that knows which projects to listen to.
- Aggregates need a `groupBy`, so a project with no tasks has no count row
  (read as 0).
- Inserting a row a collection already has is an error, so a sync write
  checks `collection.has(key)` to choose insert or update.
- Events are assumed not to be lost.

The e2e spec passes (8 of 8 steps, three runs in a row).
