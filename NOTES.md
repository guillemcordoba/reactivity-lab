# backend-task-per-topic

A feature is one self-contained module, and each open topic is applied by a
task of its own.

- `topics.rs` (152 lines) is the only generic piece. `topics.open(topic,
  reducer)` starts syncing a typed topic and returns an `OpenTopic<O>`.
- `profiles.rs` (160 lines) and `projects.rs` (461 lines) each hold a
  feature: ops, tables, reducer, handles, events.
- `node.rs` (80 lines) spawns p2panda and opens the two features.

## What is checked at compile time

| Guarantee | How |
|---|---|
| A `Topic<O>` only accepts `O` | `OpenTopic<O>::publish(op: O)` |
| A topic cannot be opened without a reducer for its operations | `open` takes `impl Reducer<O>` |
| Nothing publishes to a topic that is not open | `OpenTopic<O>` is the only publisher, and only `open` makes one |
| A reducer handles every operation of its topic | each matches its own op enum |
| Events are typed per handle | each handle's `events()` |

There is no central registry and no type erasure. `Projects` keeps its own
`HashMap<ProjectId, OpenProject>`, typed.

## How dynamic topics work

- **Opening at runtime.** `create_project` and `join_project` call
  `topics.open` with a reducer bound to that project.
- **Reopening at start.** `Projects::open` reads its own `projects` table and
  opens every project the node is in. There is no central list of topics.
- **Closing.** `leave_project` removes the project from the map and calls
  `OpenTopic::close`, which stops the task and the sync.
- **Whether a project is open is a runtime question.** `projects.project(id)`
  returns an error for a project this node is not in. Once you hold a
  `Project`, its methods cannot fail for that reason, until someone leaves it.

## What changed in behaviour

- **A write is readable as soon as it returns.** `publish` resolves only after
  this node's reducer has applied the operation.
- **Topics are applied concurrently.** Operations within one topic are applied
  in order. Across topics there is no order: every project and the profile
  each have their own task.

## What this costs

- No single order of operations across topics. Anything that depends on
  cross-topic order has to handle it explicitly.
- No transaction across features. Each reducer writes its own tables.
- A feature that needs another one has to be given its handle when it is
  opened, and two that need each other form a cycle someone has to break.
- No one place lists every operation in the app.
- One task per open topic. A node in thousands of projects has thousands of
  idle tasks.

## Rough edges found

- **A `Project` handle outlives leaving.** After `leave_project`, a `Project`
  someone still holds has a closed topic: its reads still work, its writes
  fail. Nothing at compile time prevents holding one.
- **Membership is local.** Which projects a node is in lives in its own table
  and is never synced. Renaming is an operation; joining and leaving are not.
- **A project is announced before it has a name.** `create_project` joins,
  then renames, so listeners see the project twice, first with an empty name.

## Not checked

- What p2panda does with a stream when a peer's operation fails to decode as
  the topic's op type has not been tested.
- The e2e spec has not been run against this branch: it needs a frontend
  pattern on top to pass.
