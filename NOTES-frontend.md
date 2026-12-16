# signalium-invalidate

Shows the **invalidate** pattern (TanStack Query's `invalidateQueries`) with Signalium 4.2 (dash-chat's reactivity library).

- **Reads:** `loadAndListen` (`ui/src/lib/load-and-listen.ts`, 55 lines),
  built only from Signalium's `relay` and `reactive`. Calling a read
  returns its `ReactivePromise` (`value`, `isPending`, `isRejected`,
  `error`). While something watches it, the relay listens to the handle's
  Tauri event and, once listening, loads (`state.setPromise`); when nothing
  watches it any more, its cleanup unlistens. Each store's reads are
  `loadAndListen({ load, listen })`, with no reducer: every event loads the read again.
- **Writes:** single-instance actions (`setMyProfile`, `createChat`,
  `joinChat`, `leaveChat`, `rename`, `createMessage`, `loadOlder`) are Signalium
  `task`s with `throwIfRunning: true`; per-row actions (`editMessage`,
  `deleteMessage`) are plain async methods, since several rows can be edited
  at once. Writes await the command, then the read's `reload()`. When a write resolves, what it wrote is in the read.
- **Into Svelte:** `fromSignalium` (17 lines) wraps a read in a Signalium
  `watcher` and, through `createSubscriber`, watches only while a Svelte
  effect reads it. Components disable a form's button while its task
  `isPending`, and show a read's `error`.
- **Glue:** 27 lines for the profiles store, 152 for the chats stores. Nothing in Rust of its own.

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

A `ChatStore` holds the newest `windowSize` messages in one relay: a page
(10) to start with, and a page more each time "Load older" runs. Every
event of the chat, and every write, reloads the whole window in one call,
`messages(chat, null, windowSize)`; "Load older" is the same reload with
the window a page larger, a `task` so it cannot run twice at once. The
loaded value carries `hasOlder`: whether that read filled the window.

- **One read per change**, however many pages are loaded.
- **The window is a count, not a range:** a new message pushes the oldest
  one out of view, and a delete pulls an older one in.
- **It resets when unwatched:** the relay stops listening when nothing
  watches it, and its next watch loads again, still at the window size it
  had.

## Derived state

- **In a store:** `messages = reactive(async () => (await
  this.window()).newestFirst.toReversed())`, the order the chat shows,
  oldest first.
- **Across the chats:** `byActivity = reactive(async () =>
  byActivity(await this.chats()))`, ordered by each chat's last message.
  Every message change upserts its chat on the `chats` handle, so the list
  loads again whether the chat is open or not.
- **Across features:** the home page's greeting is a `$derived` over two
  bridged reads.
- Components read a derived value's `ReactivePromise` through
  `fromSignalium(() => ....value)`: `undefined` until it resolves.

## What is awkward

- The async transform is a Babel step in a Vite build that has no other
  Babel, and it must be pointed at exactly the files that need it.
- `throwIfRunning` turns a double submit into an exception: the UI has to
  disable the button while the task runs.
- Every read in a component goes through `fromSignalium`, and a read
  passed to it runs later, from the watcher, so it must not look anything
  up from Svelte's context.
- Every change costs a read of the whole window, which grows with each
  "Load older".
- Events are assumed not to be lost.
