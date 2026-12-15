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
| `Topic<ProjectOp>` | one per project, derived from the project's id | `Rename { name }`, `SetTask { task, text }`, `DeleteTask { task }` |

Project topics come and go at runtime. A node opens one when it creates a
project or joins it by id, reopens its projects at every start, and closes
the topic when it leaves. A profile stays on the node that owns it. Nodes
find each other over mDNS on the local network.

## Backend

- `crates/projects-node/src/topic.rs`: a `Topic<O>` is typed by the
  operations it carries, and only opens as a stream of `O`.
- `crates/projects-node/src/topics.rs`: the one generic piece.
  `topics.open(topic, reducer)` returns an `OpenTopic<O>`, the only thing that
  can publish to the topic or close it.
- `crates/projects-node/src/profiles.rs` and `projects.rs`: one module per
  feature, each holding its ops, its SQLite tables, its reducer, its handles
  and its events. Every row is last-writer-wins on (timestamp, op hash).
  Deleted tasks leave tombstones.
- `crates/projects-node/src/node.rs`: spawns p2panda and opens the features.

The domain API is a handle per concept, each with its own typed events:

| Handle | Got from | Reads | Writes | `events()` |
|---|---|---|---|---|
| `Profiles` | `node.profiles()` | `my_profile()` | `set_my_profile(profile)` | `ProfileEvent`: `ProfileSet` |
| `Projects` | `node.projects()` | `all()` | `create_project(name)`, `join_project(id)`, `leave_project(id)` | `ProjectsEvent`: `ProjectUpserted`, `ProjectRemoved` |
| `Project` | `projects.project(id)` | `tasks()` | `rename`, `add_task`, `update_task`, `delete_task` | `ProjectEvent`: `TaskUpserted`, `TaskRemoved` |

- A write is readable as soon as it returns: publishing resolves once the
  feature's reducer has applied the operation.
- Operations are acked only after they are applied, so a crash replays them.
- A subscriber that falls too far behind gets `MissedEvents` and reads again.
- `projects.project(id)` fails if this node is not in the project.

Two variants of the topics runtime, with identical features on top:

| Branch | How operations are applied |
|---|---|
| `backend-task-per-topic` | Each open topic has a task of its own |
| `backend-single-loop` | One loop applies every topic's operations, one at a time |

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
