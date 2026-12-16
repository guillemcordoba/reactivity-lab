# svelte-stores

Shows the **patch** pattern (TanStack Query's `setQueryData`) with Svelte's
store contract instead of runes. It mirrors `runes-patch`'s `LiveQuery`
and `signalium-patch`'s `loadAndListen`, built here only from
`svelte/store`.

- **Reads:** `loadAndListen` (`ui/src/lib/load-and-listen.ts`, 71 lines) is
  a `readable` store. Its start function, run with the first subscriber,
  listens to the handle's Tauri event and, once listening, loads; its stop
  function, run when the last subscriber leaves, clears the value and
  unlistens. Once loaded, each event is reduced in (`reduceChats`,
  `reduceMessages`); an event before the first load loads again.
  `reload()` runs one load at a time, reads once more if asked during one,
  and does nothing while unsubscribed.
- **Stores:** plain classes of these reads; the store object also carries
  `apply`, `reload` and `update`.
- **Writes:** plain async methods that `apply` what the command returned,
  as the event it will become. When a write resolves, what it wrote is in
  any subscribed read.
- **Components** read with `$store`, which needs a top-level name: the
  chat page and `Messages` take the store into a `$derived`.
- **Glue:** 24 lines for the profiles store, 133 for the chats stores.
  Nothing in Rust of its own.

The e2e spec passes (9 of 9 steps, three runs in a row).

## Paging and live updates

`chat.window` is one `loadAndListen` whose value is the window: the
messages newest first, and whether older ones may exist. It loads the
newest page (10 messages). "Load older" reads the page before the oldest
message held (the cursor) and appends it with `update`, added to
`loadAndListen` for this, which changes the value as it is when the page
arrives, so events reduced in meanwhile are kept.

Each event is reduced into the window with `reduceMessages`: a created
message inserted by its sort key and deduplicated by id, an edited one
replaced, a deleted one removed. One created older than the window's
oldest is left out unless the window reaches the chat's first message:
"Load older" is anchored to the oldest message held, so holding it would
skip the messages in between.

- **The window resets once nobody subscribes:** leaving the chat page stops
  listening and clears the value, and coming back loads the newest page
  again, dropping the older pages loaded before.
- **No read per change:** the event carries everything the window needs.

## Derived state

- **In a store:** `messages = derived(this.window, window =>
  window?.newestFirst.toReversed())`, the order the chat shows, oldest
  first.
- **Across the chats:** `byActivity = derived(this.chats, chats => chats &&
  byActivity(chats))`, ordered by each chat's last message. Every message
  change upserts its chat on the `chats` handle, so the list is reduced
  into whether the chat is open or not. Unlike the old per-project totals,
  this needs no subscription to each chat's store: the summaries carry the
  last message.
- **Across features:** the home page's greeting is a `$derived` over
  `$myProfile` and `$chats`.

## What is awkward

- Paging needs a method the store contract has no word for (`update`):
  an older page is neither a load nor an event.
- `loadOlder` reads the window with `get`, which subscribes and
  unsubscribes around the read; harmless while the page subscribes, a
  start and stop of the listener otherwise.
- `$store` only works on top-level names, so a store reached through a
  prop is first taken into a `$derived`.
- Errors are kept minimal: a failed load rejects `reload()` and leaves the
  read as it was, so the component keeps showing "Loading…".
- Events are assumed not to be lost.
