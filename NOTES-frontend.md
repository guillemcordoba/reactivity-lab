# signalium-patch

Shows the **patch** pattern (TanStack Query's `setQueryData`) with Signalium 4.2 (dash-chat's reactivity library). The same as `signalium-invalidate`, except that each read reduces its events.

- **Reads:** `loadAndListen` (`ui/src/lib/load-and-listen.ts`, 65 lines),
  built only from Signalium's `relay` and `reactive`. Calling a read
  returns its `ReactivePromise` (`value`, `isPending`, `isRejected`,
  `error`). While something watches it, the relay listens to the handle's
  Tauri event and, once listening, loads (`state.setPromise`); when nothing
  watches it any more, its cleanup unlistens. Each store's reads are
  `loadAndListen({ load, listen, reduce })`: once loaded, each event is reduced into the value (`reduceChats`, `reduceMessages`); before that it loads again.
- **Writes:** single-instance actions (`setMyProfile`, `createChat`,
  `joinChat`, `leaveChat`, `rename`, `createMessage`, `loadOlder`) are Signalium
  `task`s with `throwIfRunning: true`; per-row actions (`editMessage`,
  `deleteMessage`) are plain async methods, since several rows can be edited
  at once. Writes `apply` what the command returned, as the event it will become. When a write resolves, what it wrote is in the read.
- **Into Svelte:** `fromSignalium` (17 lines) wraps a read in a Signalium
  `watcher` and, through `createSubscriber`, watches only while a Svelte
  effect reads it. Components disable a form's button while its task
  `isPending`, and show a read's `error`.
- **Glue:** 28 lines for the profiles store, 219 for the chats stores. Nothing in Rust of its own.

The e2e spec passes (9 of 9 steps, three runs in a row).

## Signalium's async transform

Signalium tracks what an async `reactive` reads only up to its first
`await`, unless its Babel transform rewrites the function into a generator
it can step through. Without it (checked in Node), a signal read after an
`await` is not a dependency, and even awaiting a relay's promise does not
re-run when the relay's value later changes. With it, both re-run.

`ui/vite.config.ts` runs `signaliumPreset()` from `signalium/transform`
through `vite-plugin-babel` 1.7.3, with `@babel/core` 7.29.17 and
`@babel/plugin-syntax-typescript` 7.29.17 (exact versions, all old enough
for pnpm's minimum release age). It only includes the two
`store.svelte.ts` files (profiles and chats), which hold the async
`reactive` functions; the
built bundle has them as `function*` generators. Cost: 44 Babel packages
in `node_modules`, and the UI build takes about 2.8 s instead of 2.5 s.

## What was checked

- **Async `reactive` tracks across `await` with the transform**: see
  above, checked in Node with the same preset.
- **`throwIfRunning`:** a second `run()` while one is running throws
  "Task is already running" synchronously, and `await task.run(x)`
  resolves with the function's result (checked in Node). The buttons are
  disabled while a task runs, so the e2e spec's clicks wait for them.
- **Relays stop listening when unwatched:** a relay's cleanup runs when
  its last watcher listener goes (checked in Node), and `fromSignalium`
  removes its listener when no Svelte effect reads it, as when a component
  unmounts (read in the code, not tested in the app).

## Paging and live updates

A chat's relay holds the window: the messages newest first, and whether
older ones may exist. It loads the newest page (10 messages). "Load older"
(a `task`) reads the page before the oldest message held (the cursor) and
appends it with `update`, added to `loadAndListen` for this, which changes
the value as it is when the page arrives, so events reduced in meanwhile
are kept.

Each event is reduced into the window with `reduceMessages`: a created
message inserted by its sort key and deduplicated by id, an edited one
replaced, a deleted one removed. One created older than the window's
oldest is left out unless the window reaches the chat's first message:
"Load older" is anchored to the oldest message held, so holding it would
skip the messages in between.

- **No read per change:** the event carries everything the window needs.
- **It resets when unwatched:** the relay stops listening when nothing
  watches it, and its next watch loads the newest page again, dropping the
  older pages loaded before.

## Derived state

- **In a store:** `messages = reactive(async () => (await
  this.window()).newestFirst.toReversed())`, the order the chat shows,
  oldest first.
- **Across the chats:** `byActivity = reactive(async () =>
  byActivity(await this.chats()))`, ordered by each chat's last message.
  Every message change upserts its chat on the `chats` handle, so the list
  is reduced into whether the chat is open or not.
- **Across features:** the home page's greeting is a `$derived` over two
  bridged reads.
- Components read a derived value's `ReactivePromise` through
  `fromSignalium(() => ....value)`: `undefined` until it resolves.

## What is awkward

- A write applied before its read has loaded makes it load again instead,
  without waiting for that load.
- Paging needs a method a relay has no word for (`update`): an older page
  is neither a load nor an event.
- A function created inside a `task` is wrapped in a `callback` by the
  async transform, and calling it after the task has awaited throws
  "callback must be used within a reactive function": `loadOlder`'s change
  to the window is built by a function outside the class. The task stored
  the error and nothing showed it; one e2e run found it.
- The async transform is a Babel step in a Vite build that has no other
  Babel, and it must be pointed at exactly the files that need it.
- `throwIfRunning` turns a double submit into an exception: the UI has to
  disable the button while the task runs.
- Every read in a component goes through `fromSignalium`, and a read
  passed to it runs later, from the watcher, so it must not look anything
  up from Svelte's context.
- Events are assumed not to be lost.
