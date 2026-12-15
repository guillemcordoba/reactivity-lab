# backend-task-per-topic

A feature is one folder with the same four files. The node holds the open
topics of every kind and does the publishing. Each open topic is applied by
a task of its own.

## Layout

| File | Lines | What it holds |
|---|---|---|
| `lib.rs` | 40 | `ProjectsNode`: spawns a `Node` and opens the features on it |
| `node.rs` | 210 | `Node`: p2panda, the database, the open topics, `open_topic` / `publish` / `close_topic` |
| `topic.rs` | 48 | `Topic<O>`, a topic's id typed by its operations |
| `reducer.rs` | 23 | what a feature implements: `Reducer`, and `write_order` to settle conflicting writes |
| `events.rs` | 34 | what a feature announces: `Events<E>`, `MissedEvents` |
| `profiles/` | 172 | `mod.rs` 76, `ops.rs` 16, `table.rs` 53, `apply.rs` 27 |
| `projects/` | 532 | `mod.rs` 254, `ops.rs` 18, `table.rs` 193, `apply.rs` 67 |

## What the node does with a topic

```rust
node.open_topic(topic, reducer).await?;
node.publish(topic, op).await?;
node.close_topic(topic).await?;
```

- **`open_topic`** starts syncing the topic and spawns a task. For every
  operation that arrives, whoever wrote it, the task applies it with the
  reducer and acks it, so p2panda does not replay it at the next start.
- **`publish`** publishes the operation and applies it with the same reducer
  before returning. The operation then comes back through the topic and the
  task applies it again, which changes nothing.
- **`close_topic`** stops the task and the sync.

A feature holds the node and nothing else about its topics. A `Topic<O>` is a
plain id it derives when it needs it.

## The node knows every kind of topic

```rust
pub(crate) struct Node {
    p2p: p2panda::Node,
    db: SqlitePool,
    me: VerifyingKey,
    profile_topics: OpenTopics<ProfileOp, ProfilesReducer>,
    project_topics: OpenTopics<ProjectOp, ProjectReducer>,
}
```

Each kind is one field and one short `impl Holds<Op> for Node` saying which
map belongs to which operation type. That keeps `open_topic`, `publish` and
`close_topic` as three generic methods.

## What is checked at compile time

| Guarantee | How |
|---|---|
| A `Topic<O>` only accepts `O` | `publish(topic: Topic<O>, op: O)` |
| A kind of topic is opened only with its own reducer | `open_topic` takes `<Node as Holds<O>>::Reducer` |
| Nothing publishes a kind of operation the node has no topics for | `publish` requires `Node: Holds<O>` |
| A reducer handles every operation of its topic | each matches its own op enum |
| Events are typed per handle | each handle's `events()` |

No type erasure, no casts, no boxed futures.

## What a reducer is given

```rust
async fn apply(&self, header: &Header, op: &ProjectOp) -> anyhow::Result<()>
```

The header is p2panda's own record of the operation: who wrote it and when.
There is no version type. Where two writes can conflict, the reducer asks
`write_order(header)` for a value that sorts the same way on every node, and
the later write wins. That is three operations: setting a profile, renaming
a project, and updating a task. Creating a task cannot conflict, and a
delete always wins.

An update can reach a node before the create it follows, when they come from
different peers. The update is kept, and the create then only fixes where the
task sits in the list.

## What is checked at runtime

- **Publishing to a topic that is not open.** `publish` returns an error. An
  earlier version made this a compile error by handing out a writer object
  when a topic was opened. That was dropped: the writer was one more thing
  for every feature to hold, and a handle kept after leaving a project
  failed at runtime anyway.

## How dynamic topics work

- **Opening at runtime.** `create_project` and `join_project` call
  `node.open_topic` with a reducer bound to that project.
- **Reopening at start.** `Projects::open` reads its own `projects` table and
  opens every project the node is in.
- **Closing.** `leave_project` calls `node.close_topic`.

## What this costs

- **Adding a kind of topic touches `node.rs`:** one field and one `impl`.
  Adding a feature that reuses no new kind touches only `lib.rs`.
- **The node names this app's operation types**, so it cannot be lifted into
  another app as it is. The pattern can.
- **Reducers must be safe to run twice.** They already had to be, because an
  operation is replayed after a crash. Now it happens on every local write,
  at the cost of one database write that changes nothing.
- No single order of operations across topics. See `backend-one-at-a-time`.
- No transaction across features. Each reducer writes its own tables.
- One task per open topic.

## Rough edges found

- **A `Project` handle outlives leaving.** Its reads still work, and its
  writes fail with "topic is not open".
- **Membership is local.** Which projects a node is in lives in its own table
  and is never synced. Renaming is an operation; joining and leaving are not.
- **A project is announced before it has a name.** `create_project` joins,
  then renames, so listeners see the project twice, first with an empty name.
- **Four files is a lot for profiles.** `profiles/` stores one name.

## Not checked

- What p2panda does with a stream when a peer's operation fails to decode as
  the topic's op type has not been tested.
- That a local write is announced only once is covered by the test that
  asserts the exact sequence of events, not by a test of its own.
