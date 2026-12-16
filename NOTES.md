# backend-one-at-a-time

Stacked on `backend-task-per-topic`. Everything is identical except one lock
shared by every `OpenTopics`: across all topics, only one operation is
applied at a time.

`git diff backend-task-per-topic backend-one-at-a-time -- crates` shows all
of it: 21 lines added and 12 removed, in `open_topics.rs` and `node.rs`.

## How it works

Each open topic still has a task of its own. `Node::spawn` makes one lock
and hands it to the `OpenTopics` of every kind of topic. A topic's task and
`publish` both take it before calling `Topic::apply`:

```rust
let _applying = apply_lock.lock().await;
match topic.apply(&store, header, operation.message()).await {
```

On a task per topic each open topic has a lock of its own, which only keeps
its task and `publish` from interleaving.

Tokio's mutex hands out turns in the order tasks ask for them, so operations
are applied in roughly the order they arrive at this node.

This replaced an earlier variant that funnelled every topic into one loop.
That needed type erasure, a stream map and a channel for opening and
closing topics, about 75 lines more than a task per topic, for the same
guarantee.

## Compared with a task per topic

| | Task per topic | One at a time |
|---|---|---|
| Order within a topic | yes | yes |
| One operation at a time across topics | no | yes |
| A slow `apply` | delays its own topic | delays every topic |
| Tasks | one per open topic | one per open topic |
| Type erasure | none | none |
| Compile-time guarantees | all | the same |
| Features (`profiles/`, `chats/`) | | identical |
| `open_topics.rs` | 114 lines | 117 lines |

## What one-at-a-time does and does not give

- Two `apply` calls never run at the same time, so one kind of topic can
  read another kind's store and trust it is not mid-write.
- Within a chat, operations were already applied one at a time, which is
  what lets a message's first arrival be told from a later one by reading
  the store before writing to it. That holds here too.
- It is the order in which operations arrive at this node, not an order
  peers agree on. Two nodes can still apply the same operations in
  different orders, so how writes merge stays each kind's own choice.
- It does not give a transaction across features. Each `apply` still
  commits its own writes.

## What it costs

- **`apply` must not publish.** `publish` applies the operation, and
  applying needs the lock the running `apply` is already holding, so it would
  wait forever. Today this cannot happen by accident: `Topic::apply` is given
  only its store, not the node. Giving it a way to publish would need a
  rule, or a type, that keeps it from waiting on the lock.
- **Throughput is one `apply` wide.** A slow write to SQLite in one chat
  holds up every other topic.

## Not checked

- No test asserts that two `apply` calls never overlap. The fourteen backend
  tests pass on both branches and do not depend on it.
- The publish-from-`apply` deadlock is reasoned from the code, not
  reproduced.
