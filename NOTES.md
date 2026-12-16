# backend-task-per-topic

A feature is one folder with the same three files. Each kind of topic is
one implementation of `Topic`, and the node holds a store and the open
topics of every kind. Each open topic is applied by a task of its own.

## Layout

| File | Lines | What it holds |
|---|---|---|
| `lib.rs` | 8 | the public modules |
| `node.rs` | 89 | `Node`: spawns p2panda and the database, holds every store and every `OpenTopics` |
| `topic.rs` | 35 | `Topic`, what a kind of topic implements, and `derive_topic_id` |
| `open_topics.rs` | 114 | `OpenTopics<T>`: `open`, `publish`, `close`, and the task that applies a topic |
| `profiles/` | 182 | `mod.rs` 67, `topic.rs` 43, `store.rs` 72 |
| `chats/` | 640 | `mod.rs` 244, `topic.rs` 52, `store.rs` 344 |

## What a kind of topic says

```rust
impl Topic for ChatTopic {
    type Op = ChatOp;
    type Store = ChatsStore;
    fn id(&self) -> p2panda::Topic { ... }
    async fn apply(&self, store: &ChatsStore, header: &Header, op: &ChatOp)
        -> anyhow::Result<()> { ... }
}
```

What goes on the wire, where it is applied, and how, in one place. A value
of the type is one topic: `ChatTopic(chat_id)` derives the topic's
id and tells `apply` which chat an operation belongs to, so nothing has
to be bound to a chat at runtime.

## What the node does with a topic

```rust
self.chat_topics.open(topic).await?;
self.chat_topics.publish(&topic, op).await?;
self.chat_topics.close(&topic).await?;
```

- **`open`** starts syncing the topic and spawns a task. For every operation
  that arrives, whoever wrote it, the task applies it and acks it, so
  p2panda does not replay it at the next start.
- **`publish`** publishes the operation and applies it before returning. The
  operation then comes back through the topic and the task applies it
  again, which changes nothing. A lock per open topic keeps the task and
  `publish` from applying at the same time.
- **`close`** stops the task and the sync.

A handle (`ProfilesHandle`, `ChatHandle`) is built on demand from the node
and one topic. It holds nothing else.

## The node holds every kind of topic

```rust
pub struct Node {
    me: VerifyingKey,
    pub(crate) profiles_store: ProfilesStore,
    pub(crate) profile_topics: OpenTopics<ProfileTopic>,
    pub(crate) chats_store: ChatsStore,
    pub(crate) chat_topics: OpenTopics<ChatTopic>,
}
```

Each kind is two fields. A feature's own `impl Node` block (in its
`mod.rs`) adds its reads, writes and handles.

## What is checked at compile time

| Guarantee | How |
|---|---|
| A topic only accepts its own operations | `publish(&T, T::Op)` |
| A topic is applied to its own store | `apply` takes `&T::Store` |
| `apply` handles every operation of its topic | each matches its own op enum |
| Events are typed per handle | each handle's `events()` |

No type erasure, no casts, no boxed futures.

## How writes merge

`apply` is given the operation's p2panda header: who wrote it and when.
Where two writes can conflict, it derives a value from the header that sorts
the same way on every node, and the later write wins. That is three
operations: setting a profile, renaming a chat, and editing a message.
Creating a message cannot conflict, and a delete always wins. The same key
orders messages, so one that arrives late sorts where it was written. This
is each kind's own choice: `Topic` says nothing about it.

An edit can reach a node before the create it follows, when they come from
different peers. The edit is kept, and the create then only fixes where the
message sits in the chat.

## Events

A store announces its own changes on a broadcast channel, so an event goes
out only when a write changed something, whether it came from this node or
a peer. Every chat's message events share one channel, and a
`ChatHandle`'s `events()` filters it to its own chat. A subscriber
that falls behind gets `Lagged` and is expected to read again.

## What is checked at runtime

- **Publishing to a topic that is not open.** `publish` returns an error.
- **A handle for a chat this node is not in.** `node.chat(id)` fails.

## How dynamic topics work

- **Opening at runtime.** `create_chat` and `join_chat` open the
  chat's topic.
- **Reopening at start.** `Node::spawn` reads the joined chats from the
  store and opens each.
- **Closing.** `leave_chat` closes it.

## What this costs

- **Adding a kind of topic touches `node.rs`:** two fields.
- **The node names this app's topic types**, so it cannot be lifted into
  another app as it is. `OpenTopics` and `Topic` can.
- **`apply` must be safe to run twice.** It already had to be, because an
  operation is replayed after a crash. Now it happens on every local write,
  at the cost of one database write that changes nothing.
- **`apply` is given only its store**, so it cannot publish or read another
  feature's store.
- No single order of operations across topics. See `backend-one-at-a-time`.
- No transaction across features. Each `apply` writes its own tables.
- One task per open topic.

## Rough edges found

- **A `ChatHandle` outlives leaving.** Its reads still work, and its
  writes fail with "topic is not open".
- **Membership is local.** Which chats a node is in lives in its own table
  and is never synced. Renaming is an operation; joining and leaving are not.
- **A chat is announced before it has a name.** `create_chat` joins,
  then renames, so listeners see the chat twice, first with an empty name.

## Not checked

- What p2panda does with a stream when a peer's operation fails to decode as
  the topic's op type has not been tested.
- That a local write is announced only once is covered by the test that
  asserts the exact sequence of events, not by a test of its own.
