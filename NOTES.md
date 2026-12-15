# backend-single-loop

Stacked on `backend-task-per-topic`. The features, their handles and the
`open` / `publish` / `close` API are identical. Only `topics.rs` differs:
every open topic is applied by one shared loop, one operation at a time.

`git diff backend-task-per-topic backend-single-loop -- crates` shows exactly
what the single order costs: `topics.rs` goes from 152 to 228 lines.

## How it works

- `Topics::new` starts the loop. `open` hands it the topic's stream of
  operations instead of spawning a task, and `close` asks it to drop that
  stream.
- The loop holds every topic's stream in one `StreamMap`, takes whichever
  operation is ready next, and applies it before taking another.
- Projects opened or closed at runtime reach the loop over the same channel.

## Compared with a task per topic

| | Task per topic | Single loop |
|---|---|---|
| Order within a topic | yes | yes |
| One order across topics | no | yes, the order operations reach the loop |
| A slow reducer | delays its own topic | delays every topic |
| Tasks | one per open topic | one in total |
| Type erasure | none | each operation is boxed as a future, inside `topics.rs` only |
| Compile-time guarantees | all | the same: the erasure happens after the typed reducer is bound |
| Runtime | 152 lines | 228 lines |

## What the single order does and does not give

- Two reducers never run at the same time, so a reducer can read another
  feature's table and trust it is not mid-write.
- It is the order in which operations arrive at this node, not an order
  peers agree on. Two nodes can still apply the same operations in
  different orders, so conflict resolution stays in each reducer.
- It does not give a transaction across features. Each reducer still commits
  its own writes.

## Not checked

- No test asserts the cross-topic order. The five backend tests pass on both
  branches and do not depend on it.
- Closing is asynchronous: `close` returns once the loop has been asked to
  drop the topic, not once it has. An operation already taken from the
  stream is still applied.
- The e2e spec has not been run against this branch: it needs a frontend
  pattern on top to pass.
