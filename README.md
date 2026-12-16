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
`leave_project` and `delete_task` the id they removed. The handles' API is
unchanged.

`src-tauri/src/events.rs` forwards every handle's events to the webview as
Tauri events, one name per handle: `profiles`, `projects` and
`project:<id>`. The payload is one of the handle's events, or
`{ "type": "missed" }` when the handle fell behind and dropped some. Tauri
events go to every listener, so it forwards the events of every project
this node is in, starting a forwarder when a project is joined and
stopping it when the project is left. Each feature's `commands.ts` has a
typed listener per handle (`listenToProfiles`, `listenToProjects`,
`listenToProject(id)`), built on `ui/src/lib/events.ts`.

Every live read starts the same way: `listen` to its handle, and only once
that resolves, load the read with `invoke`, so no event falls in between.
It stops listening when nothing reads it any more, and keeps only the
latest load's result if two overlap. Then each branch shows one of two
patterns:

- **Invalidate** (TanStack Query's `invalidateQueries`): any event loads
  the read again, and the payload is ignored. A write awaits the command
  and then a load, so when it resolves, what it wrote is in the read.
- **Patch** (TanStack Query's `setQueryData`): once loaded, each event is
  applied to the held value, as an upsert or a removal by id, so applying
  it twice changes nothing. A `missed` event, or one that arrives before
  the first load, loads again. A write applies what its command returned,
  as the event it will become, before resolving.

Each feature is a folder in `ui/src/lib`, importable on its own:
`profiles/` and `projects/` never import each other.

```
ui/src/lib/profiles/
  types.ts        hand-written mirrors of the Rust types
  commands.ts     its Tauri commands, typed
  store.ts        the store interfaces, and a Svelte context per store
  <pattern>.ts    createProfilesStore(): what each branch implements
ui/src/lib/projects/
  types.ts  commands.ts  store.ts  <pattern>.ts
```

There are three stores, one per Rust handle:

| Store | Mirrors | Reads | Writes |
|---|---|---|---|
| `ProfilesStore` | `ProfilesHandle` | `myProfile` | `setMyProfile` |
| `ProjectsStore` | the node's project methods | `projects`, `project(id)` | `createProject`, `joinProject`, `leaveProject` |
| `ProjectStore` | `ProjectHandle` | `tasks` | `rename`, `addTask`, `updateTask`, `deleteTask` |

`+layout.svelte` creates the profiles and projects stores and puts each in
its own context. `projectsStore.project(id)` returns the same `ProjectStore`
for the same project until this node leaves it, and the project page passes
it down as a prop.

A store never races its own state: when one of its writes resolves, what
it wrote is already in the store's reads. An invalidate store loads the read
again before resolving. A patch store applies what the command returned,
and the event that announces the same change a moment later applies it
again, which changes nothing. The frontend holds no versions, so on a
patch branch a returned value applied after a newer peer event for the
same object overwrites it until that object's next event.

What a read is depends on the branch: each exposes reads in its own
library's native type, so the components differ per branch too. On this
branch a read is `FetchedOnce`, a runes class with `current` and `error`,
fetched the first time it is read and never again. Only this node's own
writes reach it, so the e2e spec is expected to fail here at the first
step that needs a peer's change to show up by itself.

| Branch | Pattern | A store's read |
|---|---|---|
| `runes-invalidate` | Invalidate | `InvalidatedQuery`, a runes class on `createSubscriber` |
| `runes-patch` | Patch | `LiveValue` / `LiveCollection`, runes classes holding a `SvelteMap` |
| `svelte-stores` | Patch | A Svelte store (the store contract), read with `$store` |
| `tanstack-db` | Patch | A TanStack DB `Collection` the store owns, queried in components with `useLiveQuery`: a load is a snapshot write, each event a sync write |
| `solid-signals` | Patch | A Solid writable async memo, bridged into components with `createSubscriber`: a load re-runs it, each event goes through its setter |
| `signalium` | Invalidate | A Signalium `ReactivePromise` (a relay that loads again), bridged into components with a watcher and `createSubscriber` |
| `graphql` | Invalidate | A runes class over an urql query, run again on each event; types generated from an `async-graphql` schema |

All of them are on `backend-task-per-topic`. Each frontend branch's
`NOTES-frontend.md` compares:

- how much glue code it needs;
- how loading and errors look;
- whether unsubscribing tears the subscription down;
- type safety;
- whether a project's tasks stay subscribed after you navigate away;
- what happens when a change is missed.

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
with its own derived primitive:

- **In a store:** the open project's task count (`ProjectStore.taskCount`).
- **Across a changing set of stores:** each project row's task count and
  the total under the list (`ProjectsStore.totalTasks`, over every project
  this node is in). After the restart, a task Bob adds to a project Alice
  has not opened must update both.
- **Across features, in a component:** the home page's greeting, "Alice B ·
  2 projects", combines the profiles and projects stores in the page, so
  the stores stay apart.
