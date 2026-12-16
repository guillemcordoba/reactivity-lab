# Reactivity Lab

A small Tauri + Svelte 5 app (a profile, projects and their tasks) running a
real p2panda node. It exists to explore, ahead of the dash-chat node refactor:

- how to shape a node's API so it stays simple as the domain grows;
- how to get state that Rust owns into a Svelte UI reactively.

## Domain

Two kinds of topics, each a type that says what its operations are, so that
neither can carry the other's:

| Topic | How many | Operations |
|---|---|---|
| `ProfileTopic` | one per node, derived from its key | `SetProfile(profile)` |
| `ProjectTopic` | one per project, derived from the project's id | `Rename { name }`, `CreateTask { task, text }`, `UpdateTask { task, text }`, `DeleteTask { task }` |

Project topics come and go at runtime. A node opens one when it creates a
project or joins it by id, reopens its projects at every start, and closes
the topic when it leaves. A profile stays on the node that owns it. Nodes
find each other over mDNS on the local network.

## Backend

```
crates/projects-node/src/
  lib.rs          the public modules
  node.rs         Node: spawns p2panda and the database, holds every store and open topics
  topic.rs        Topic: what a kind of topic implements
  open_topics.rs  OpenTopics<T>: syncs, applies and publishes the open topics of one kind
  profiles/       one folder per feature, the same three files in each
    mod.rs          the public API: the handle, data types, events
    topic.rs        the topic: its operations and how they are applied
    store.rs        the SQL, and the events a change announces
  projects/
    mod.rs  topic.rs  store.rs
```

A kind of topic is one implementation of `Topic`:

```rust
pub(crate) trait Topic: Clone + Debug + Send + Sync + 'static {
    type Op;     // what goes on the wire
    type Store;  // where its operations are applied
    fn id(&self) -> p2panda::Topic;
    async fn apply(&self, store: &Self::Store, header: &Header, op: &Self::Op)
        -> anyhow::Result<()>;
}
```

- A value of the type is one topic of that kind (`ProjectTopic(project_id)`),
  so `apply` knows which project an operation belongs to.
- `Node` holds one store and one `OpenTopics<T>` per kind. `OpenTopics` does
  three things: `open(topic)`, `publish(&topic, op)` and `close(&topic)`.
- `publish` publishes the operation and applies it before returning. The
  same operation comes back through the topic a moment later and is applied
  again, which changes nothing.
- `apply` gets the operation and its p2panda header, which says who wrote it
  and when. How concurrent writes merge is each kind's own choice: here, the
  later write wins on every node, a delete always wins, and deleted tasks
  leave tombstones.
- A store announces its own changes on a broadcast channel, so an event goes
  out only when a write changed something.
- The crate exposes a public module per feature
  (`projects_node::projects::Task`). Topics, ops and stores stay private.

The domain API is the node and a handle per topic, built on demand:

| Handle | Got from | Reads | Writes | `events()` |
|---|---|---|---|---|
| `ProfilesHandle` | `node.profiles()` | `my_profile()` | `set_my_profile(profile)` | `ProfileEvent`: `ProfileSet` |
| `Node` | | `projects()` | `create_project(name)`, `join_project(id)`, `leave_project(id)` | `projects_events()`, `ProjectsEvent`: `ProjectUpserted`, `ProjectRemoved` |
| `ProjectHandle` | `node.project(id)` | `tasks()` | `rename`, `add_task`, `update_task`, `delete_task` | `ProjectEvent`: `TaskUpserted`, `TaskRemoved` |

- A write is readable as soon as it returns.
- Operations are acked only after they are applied, so a crash replays them.
- `apply` must be safe to run twice on the same operation.
- Events are `Result<E, BroadcastStreamRecvError>`: a subscriber that falls
  too far behind gets `Lagged` and reads again.
- `node.project(id)` fails if this node is not in the project.

Two variants of how operations are applied, with identical features on top:

| Branch | How operations are applied |
|---|---|
| `backend-task-per-topic` | Each open topic has a task of its own, and they run side by side |
| `backend-one-at-a-time` | The same tasks share one lock: one operation is applied at a time across all topics |
| `backend-single-loop` | Every topic funnelled into one loop. Kept for reference, on the previous structure |

Each has a `NOTES.md` with what it guarantees and what it costs.

## Frontend

`src-tauri` has thin commands over the handles. A write returns what it
wrote, read back from the node in the command (the node already guarantees
that a write is readable as soon as it returns): `set_my_profile` returns
the `Profile`, `create_project`, `join_project` and `rename_project` the
`ProjectSummary`, `add_task` and `update_task` the `Task`, and
`leave_project` and `delete_task` the id they removed. `task(project_id,
task_id)` reads one task back, `null` if it is gone. The handles' API is
unchanged.

`src-tauri/src/events.rs` forwards every handle's events to the webview as
Tauri events, one name per handle: `profiles`, `projects` and
`project:<id>`, with the handle's event as the payload. Tauri events go to
every listener, so it forwards the events of every project this node is
in, starting a forwarder when a project is joined and stopping it when the
project is left. Each feature's `commands.ts` has a typed listener per
handle (`listenToProfiles`, `listenToProjects`, `listenToProject(id)`).

Events are assumed not to be lost. A handle that falls too far behind
drops events; the backend only logs it, and the frontend does not recover.

Each feature is a folder in `ui/src/lib`, importable on its own:
`profiles/` and `projects/` never import each other.

```
ui/src/lib/profiles/
  types.ts          hand-written mirrors of the Rust types
  commands.ts       its Tauri commands and event listener, typed
  store.svelte.ts   ProfilesStore, and its Svelte context
ui/src/lib/projects/
  types.ts  commands.ts  store.svelte.ts
  reduce.ts         reducers: a list with one event applied, an upsert or a
                    removal by id
```

There are three stores, one per Rust handle, each a plain class (except on
the two `tanstack-query` branches, which have no stores: the query cache is
the store, and each feature has query, mutation and event modules instead):

| Store | Mirrors | Reads | Writes |
|---|---|---|---|
| `ProfilesStore` | `ProfilesHandle` | `myProfile` | `setMyProfile` |
| `ProjectsStore` | the node's project methods | `projects`, `project(id)`, `totalTasks` | `createProject`, `joinProject`, `leaveProject` |
| `ProjectStore` | `ProjectHandle` | `tasks`, `taskCount` | `rename`, `addTask`, `updateTask`, `deleteTask` |

`+layout.svelte` creates the profiles and projects stores and puts each in
its own context; they live as long as the app. `projectsStore.project(id)`
returns the same `ProjectStore` for the same project until this node leaves
it, and the project page passes it down as a prop. `ProjectsStore` gives
each listed project its store when the list is loaded or patched, not from
a template: a `$state` created while a template runs is not tracked by it.
A read is `undefined`
until loaded.

On a live branch, a read listens to its handle and, once listening, loads,
so no event falls in between. On `runes-invalidate`, `solid-signals` and
`graphql` a store listens from its construction for as long as it lives,
whatever is on screen; on the two `tanstack-query` branches the events are
wired into the query cache once, for the app's life, and a project is
followed from its first read until it is left; on `runes-patch`,
`svelte-stores`, both `tanstack-db` branches and the Signalium ones a read
listens only while something reads it. Then each branch shows one of two
patterns:

- **Invalidate** (TanStack Query's `invalidateQueries`): any event loads
  the read again, and the payload is ignored. A write awaits the command
  and then a load.
- **Patch** (TanStack Query's `setQueryData`): once loaded, each event is
  reduced into the held value (`reduceTasks`), so applying it twice changes
  nothing. An event that arrives before the first load loads again. A write
  applies what its command returned, as the event it will become.

Either way, when a write resolves, what it wrote is in the store. `load()`
runs one read at a time, and reads once more if asked during one.

The frontend holds no versions, so on a patch branch a value a command
returned, applied after a newer peer event for the same object, overwrites
it until that object's next event.

On this branch the stores load once, when created, and never listen: only
this node's own writes reach them, so the e2e spec is expected to fail
here at the first step that needs a peer's change to show up by itself.
Each live branch expresses the same three stores in its own library:

| Branch | Pattern | A store's read |
|---|---|---|
| `runes-invalidate` | Invalidate | A `$state` field, loaded again on each event |
| `runes-patch` | Patch | A `LiveQuery`: listens while read, reduces each event into its value; components `await` it under Svelte's experimental async |
| `svelte-stores` | Patch | `loadAndListen`, a `readable` store that listens while subscribed and reduces each event in, read with `$store` |
| `tanstack-db` | Patch | TanStack DB, normalized: one collection per entity type (profiles, projects, every task), each event a sync write; lists and counts are live queries |
| `tanstack-db-invalidate` | Fine-grained invalidate | The same collections and queries; a project's event carries only a task id, and that one task is read again |
| `tanstack-query-invalidate` | Fine-grained invalidate | TanStack Query, no stores: the query cache is the store, with key factories, `queryOptions` and events wired once. A query per task and one per project's list of ids; an event invalidates only the task it names, or the list when a task is added or removed. Caches query results, unlike TanStack DB's normalized rows |
| `tanstack-query-patch` | Patch | TanStack Query, laid out the same way; an event is reduced into the cached result with `setQueryData` |
| `solid-signals` | Patch | A Solid signal, set through its setter on each event, bridged into components |
| `signalium-invalidate` | Invalidate | `loadAndListen`, a Signalium relay that listens while watched and loads again on each event; writes are Signalium `task`s; bridged into components |
| `signalium-patch` | Patch | The same relay, reducing each event into its value |
| `graphql` | Invalidate | A `$state` field set by a GraphQL query run through urql, run again on each event; types generated from an `async-graphql` schema |

All of them are on `backend-task-per-topic` (`signalium-patch` on
`signalium-invalidate`, `tanstack-db-invalidate` on `tanstack-db`). Each
frontend branch's `NOTES-frontend.md` says which pattern it shows, how it
expresses derived state, and what is awkward.

## Running

```sh
nix develop
pnpm install
just test-node      # backend tests, including two nodes syncing over localhost
just e2e            # builds the e2e app and runs the spec against two instances
just dev alice      # run the app with its data in .dbs/alice
```

The e2e spec (`e2e/app.spec.ts`) runs two instances, Alice and Bob, on a
network of their own:

1. Alice creates her profile and renames it.
2. Alice creates two projects, and adds, edits and deletes tasks in them.
3. Bob joins one project by its id and gets its name and tasks.
4. Each side's edits must show up on the other without any interaction.
5. Alice restarts and still has her profile, projects and tasks.
6. Alice leaves the project, and Bob still has it.

Along the way it checks three derived values, which every branch expresses
in its own library's way (plain getters on this branch and the runes ones):

- **In a store:** the open project's task count (`ProjectStore.taskCount`).
- **Across a changing set of stores:** each project row's task count and
  the total under the list (`ProjectsStore.totalTasks`, over every project
  this node is in). After the restart, a task Bob adds to a project Alice
  has not opened must update both.
- **Across features, in a component:** the home page's greeting, "Alice B ·
  2 projects", combines the profiles and projects stores in the page, so
  the stores stay apart.
