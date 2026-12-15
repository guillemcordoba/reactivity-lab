# Reactivity Lab

A small Tauri + Svelte 5 app (a profile, projects and their tasks) running a
real p2panda node. It exists to explore, ahead of the dash-chat node refactor:

- how to shape a node's API so it stays simple as the domain grows;
- how to get state that Rust owns into a Svelte UI reactively.

## Domain

Two kinds of topics, each typed by its operations so that neither can carry
the other's:

| Topic | How many | Operations |
|---|---|---|
| `Topic<ProfileOp>` | one per node, derived from its key | `SetProfile(profile)` |
| `Topic<ProjectOp>` | one per project, derived from the project's id | `Rename { name }`, `CreateTask { task, text }`, `UpdateTask { task, text }`, `DeleteTask { task }` |

Project topics come and go at runtime. A node opens one when it creates a
project or joins it by id, reopens its projects at every start, and closes
the topic when it leaves. A profile stays on the node that owns it. Nodes
find each other over mDNS on the local network.

## Backend

```
crates/projects-node/src/
  lib.rs          ProjectsNode: spawns a Node and opens the features on it
  node.rs         Node: p2panda, the database, and the topics that are open
  topic.rs        Topic<O>: a topic's id, typed by the operations it carries
  reducer.rs      what a feature implements: Reducer
  events.rs       what a feature announces to its listeners
  profiles/       one folder per feature, the same four files in each
    mod.rs          the public API: handles, data types, events
    ops.rs          what goes on the wire
    table.rs        the SQL
    apply.rs        the reducer
  projects/
    mod.rs  ops.rs  table.rs  apply.rs
```

The node does three things with a topic:

```rust
node.open_topic(topic, reducer).await?;
node.publish(topic, op).await?;
node.close_topic(topic).await?;
```

- `Node` has one typed map of open topics per kind of topic the app has
  (`profile_topics`, `project_topics`). The struct is the one place that
  lists them all, and there is no type erasure.
- A `Topic<O>` only accepts `O`, and `open_topic` only accepts the reducer
  that kind of topic is declared with.
- `publish` publishes the operation and applies it with the topic's reducer.
  The same operation comes back through the topic a moment later and is
  applied again, which changes nothing.
- A feature is opened with `Profiles::open(&node)`: the node carries p2panda,
  the database and this node's key.
- A reducer gets the operation and its p2panda header, which says who wrote
  it and when. Where two writes can conflict (a profile, a project's name, a
  task's text), the later one wins on every node. A delete always wins, and
  deleted tasks leave tombstones.
- The crate exposes a public module per feature
  (`projects_node::projects::Task`). Ops, tables and reducers stay private.

The domain API is a handle per concept, each with its own typed events:

| Handle | Got from | Reads | Writes | `events()` |
|---|---|---|---|---|
| `Profiles` | `node.profiles()` | `my_profile()` | `set_my_profile(profile)` | `ProfileEvent`: `ProfileSet` |
| `Projects` | `node.projects()` | `all()` | `create_project(name)`, `join_project(id)`, `leave_project(id)` | `ProjectsEvent`: `ProjectUpserted`, `ProjectRemoved` |
| `Project` | `projects.project(id)` | `tasks()` | `rename`, `add_task`, `update_task`, `delete_task` | `ProjectEvent`: `TaskUpserted`, `TaskRemoved` |

- A write is readable as soon as it returns.
- Operations are acked only after they are applied, so a crash replays them.
- Reducers must be safe to run twice on the same operation.
- A subscriber that falls too far behind gets `MissedEvents` and reads again.
- `projects.project(id)` fails if this node is not in the project.

Two variants of `node.rs`, with identical features on top:

| Branch | How operations are applied |
|---|---|
| `backend-task-per-topic` | Each open topic has a task of its own, and they run side by side |
| `backend-one-at-a-time` | The same tasks take turns: one operation is applied at a time across all topics |

Each has a `NOTES.md` with what it guarantees and what it costs.

## Frontend

`src-tauri` has thin commands over the handles. TypeScript types are written
by hand in `ui/src/lib/types.ts`.

Components only use `AppStore` (`ui/src/lib/store/app-store.ts`). Reads return
a `Query<T>` with `current` and `error`. `ui/src/lib/store/index.ts` picks the
implementation, and that is the line each frontend branch changes.

Without a frontend branch, reads fetch once and never update. The e2e spec is
expected to fail there, at the first step that needs a change to show up by
itself.

| Branch | Frontend | Transport |
|---|---|---|
| `runes-invalidate` | Runes class with `createSubscriber` | Events saying what changed, then the frontend fetches again |
| `runes-channel-diff` | Runes with `SvelteMap` | `Channel` sending a snapshot, then diffs with a sequence number |
| `svelte-stores` | `readable` stores whose start/stop opens and closes the subscription | Channel or events |
| `signalium-subscriptions` | Signalium relays bridged with `createSubscriber` | `tauri-plugin-subscriptions` (dash-chat's approach today) |
| `tanstack-db` | Custom TanStack DB collection, `useLiveQuery`, optimistic writes | Channel, with mutations through `invoke` |

Each frontend branch's `NOTES.md` compares:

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
