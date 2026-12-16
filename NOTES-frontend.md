# runes-patch

Shows the **patch** pattern (TanStack Query's `setQueryData`) with Svelte
runes and Svelte's async support.

- **Reads:** each is a `LiveQuery` (`ui/src/lib/live-query.svelte.ts`,
  78 lines), given how to `load` it, how to `listen` to its handle's Tauri
  event, and a `reduce`r that applies one event to the value. Stores are
  plain classes holding them: `profilesStore.myProfile`,
  `chatsStore.chats`, `chat.window`.
- **Lazy:** a `LiveQuery` starts listening on its first read, through
  Svelte's `createSubscriber`, and, once listening, loads. It stops
  listening when nothing reads it any more, such as when the chat page
  unmounts.
- **Events:** once loaded, each is reduced into the value; before that, it
  loads again. A write reduces what its command returned, as the event it
  will become, so when it resolves, what it wrote is in the store.
- **One load at a time:** asked for during a load, `load()` reads once
  more after it, so what it ends with is at least as new as the ask.
- **Glue:** 24 lines for the profiles store, 136 for the chats stores, 68
  for the reducers. Nothing in Rust of its own.

The e2e spec passes (9 of 9 steps, three runs in a row).

## Paging and live updates

`chat.window` is one `LiveQuery` whose value is the window: the messages
newest first, and whether older ones may exist. It loads the newest page
(10 messages). "Load older" reads the page before the oldest message held
(the cursor) and appends it with `update`, a method added to `LiveQuery`
for this, which applies a change to the value as it is when the page
arrives, so events reduced in meanwhile are kept.

Each event is reduced into the window with `reduceMessages`: a created
message is inserted by its sort key and deduplicated by id, an edited one
replaced, a deleted one removed. One created older than the window's oldest
is left out unless the window reaches the chat's first message: "Load
older" is anchored to the oldest message held, so holding it would skip the
messages in between.

- **The window resets when it is next read after nobody read it:** leaving
  the chat page stops listening, and coming back loads the newest page
  again, dropping the older pages loaded before. Nothing else could keep
  them live while nobody listens.
- **No read per change:** the event carries everything the window needs.

## Async Svelte

`svelte.config.js` turns on `compilerOptions.experimental.async`, so
components `await` their reads: `const messages = $derived(await
chat.messages)`. One `<svelte:boundary>` in `+layout.svelte` shows its
`pending` snippet until the first reads resolve and its `failed` snippet if
one throws, so components hold no loading or error branches. Later changes
keep the old content until the new value is ready.

`value` returns a new resolved promise each time the value changes, and it
reads the query's `$state` synchronously before returning, so every change
re-runs every `await` of it.

The flag is experimental: Svelte says the details "are subject to breaking
changes outside of a semver major release", and the flag goes away in
Svelte 6.

## Derived state

- **In a store:** `get messages()` returns `this.window.value.then(...)`,
  the window reversed into the order the chat shows, oldest first.
- **Across the chats:** `get byActivity()` on `ChatsStore` returns
  `this.chats.value.then(byActivity)`, ordered by each chat's last message.
  Every message change upserts its chat on the `chats` handle, so the list
  is reduced into whether the chat is open or not.
- **Across features:** the home page awaits both stores' reads into
  `$derived`s and combines them in a third.

## What is awkward

- Reads inside a `.then` callback are not tracked: a derived promise only
  stays live because `value` reads its `$state` before the first
  `.then`.
- Paging needs a method `LiveQuery` did not have (`update`), since an
  older page is neither a load nor an event.
- The window resets after the chat page unmounts (above).
- Experimental: one flag, but every component now relies on it.
- The frontend holds no versions, so a command's returned value reduced in
  after a newer peer event for the same message overwrites it until that
  message's next event. Events are assumed not to be lost.
