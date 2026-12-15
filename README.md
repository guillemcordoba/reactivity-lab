# Reactivity Lab

A small Tauri + Svelte 5 todo app running a real p2panda node. It exists
to compare ways of getting state that Rust owns into a Svelte UI reactively,
ahead of the dash-chat node refactor.

`main` holds everything the patterns share. Each pattern is one branch, one
commit on top of `main`, with a `NOTES.md` that compares it with the others.

## Domain

Two kinds of topics, typed so that neither can carry the other's operations:

| Topic kind | How many | Operations |
|---|---|---|
| `kind::Profile` | one per node, derived from its key | `SetProfile(profile)` |
| `kind::TodoList` | one, shared by every node on the network | `SetTodo { todo, text }`, `DeleteTodo { todo }` |

Every node syncs the todo list. A profile stays on the node that owns it.
Nodes find each other over mDNS on the local network.

- `crates/todo-node/src/topic.rs`: `TopicKind` names each kind's `Op` type.
  A `Topic<K>` only opens as a stream of `K::Op`.
- `crates/todo-node/src/projection.rs`: the SQLite read model (`profiles` and
  `todos` tables). Every row is last-writer-wins on (timestamp, op hash).
  Deleted todos leave tombstones.
- The domain API is a handle per topic, each with its own typed events:

  | Handle | Got from | Reads | Writes | `events()` |
  |---|---|---|---|---|
  | `Profiles` | `node.profiles()` | `my_profile()` | `set_my_profile(profile)` | `ProfileEvent`: `ProfileSet` |
  | `TodoList` | `node.todo_list()` | `todos()` | `add_todo`, `update_todo`, `delete_todo` | `TodoListEvent`: `TodoUpserted`, `TodoRemoved` |

  A subscriber that falls too far behind gets `MissedEvents` and reads again.
  Operations are acked only after they are projected, so a crash replays them.
- `src-tauri`: thin commands over the handles. TypeScript types are written
  by hand in `ui/src/lib/types.ts`.

## Frontend contract

Components only use `TodoStore` (`ui/src/lib/store/todo-store.ts`). Reads
return a `Query<T>` with `current` and `error`. `ui/src/lib/store/index.ts`
picks the implementation, and that is the line each branch changes.

On `main`, reads fetch once and never update. The e2e spec is expected to
fail there, at the first step that needs a change to show up by itself.

## Branches

| Branch | Frontend | Transport |
|---|---|---|
| `main` | Fetch once, no reactivity | Commands only |
| `runes-invalidate` | Runes class with `createSubscriber` | Events saying what changed, then the frontend fetches again |
| `runes-channel-diff` | Runes with `SvelteMap` | `Channel` sending a snapshot, then diffs with a sequence number |
| `svelte-stores` | `readable` stores whose start/stop opens and closes the subscription | Channel or events |
| `signalium-subscriptions` | Signalium relays bridged with `createSubscriber` | `tauri-plugin-subscriptions` (dash-chat's approach today) |
| `tanstack-db` | Custom TanStack DB collection, `useLiveQuery`, optimistic writes | Channel, with mutations through `invoke` |

Each branch's `NOTES.md` compares:

- how much glue code it needs;
- how loading and errors look;
- whether unsubscribing tears the subscription down;
- type safety;
- what happens when a change is missed.

## Running

```sh
nix develop
pnpm install
just test-node      # backend tests, including two nodes syncing over localhost
just e2e            # builds the e2e app and runs the spec against two instances
just dev alice      # run the app with its data in .dbs/alice
```

The e2e spec (`e2e/todo.spec.ts`) runs two instances, Alice and Bob, on a
network of their own:

1. Alice creates her profile and renames it.
2. Alice adds, edits and deletes todos.
3. The todos show up on Bob's side by themselves, and Alice's profile does not.
4. Each side's edits must show up on the other without any interaction.
5. Alice restarts and still has her profile and the todos.
