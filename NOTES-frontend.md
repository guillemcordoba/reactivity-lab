# runes-invalidate

Shows the **invalidate** pattern (TanStack Query's `invalidateQueries`)
with plain Svelte classes: any event of a handle loads that handle's read
again, and the event's payload is ignored.

- **Stores:** one class per Rust handle, with a `$state` field per read
  (`undefined` until loaded). The constructor `listen`s to the handle's
  Tauri event with `() => this.load()` and, once listening, loads. `load()`
  runs one read at a time: asked for during a read, it reads once more
  after it, so what it ends with is at least as new as the ask.
- **Writes:** await the command, then `load()`. When a write resolves, what
  it wrote is in the store. A message write loads the chat; the chat list
  follows its own event.
- **Listening:** for as long as the store lives. `ProfilesStore` and
  `ChatsStore` live as long as the app; a `ChatStore` from when the chat is
  first opened until a load no longer lists the chat, when it stops
  listening.
- **Glue:** 45 lines for the profiles store and 170 for the
  chats stores. Nothing in Rust of its own.

The e2e spec passes (9 of 9 steps, three runs in a row).

## Paging and live updates

A `ChatStore` holds the newest `windowSize` messages: one page (10) to
start with, and a page more each time "Load older" is pressed. Every event
of the chat, and every write, reads the whole window again in one call,
`messages(chat, null, windowSize)`. "Load older" is the same read with the
window a page larger: it does not use the cursor. `hasOlder` is whether the
last read filled the window.

- **One read per change**, however many pages are loaded: no page is read
  on its own, so pages never disagree with each other.
- **The window is a count, not a range.** A new message pushes the oldest
  one out of view, and a deleted one pulls an older one in: what is on
  screen above the newest messages shifts by one on every change.
- Appending the page before the oldest message held (the cursor) would race
  an event's reload of the window; making it the same coalesced read
  avoids that.

## Derived state

- **In a store:** `get messages()` reverses the newest-first window into the
  order the chat shows, oldest first.
- **Across the chats:** `get byActivity()` sorts the chat list by each
  chat's last message (`byActivity` in `reduce.ts`). Every message change
  upserts its chat on the `chats` handle, so the list loads again, open
  chat or not.
- **Across features:** the home page's greeting is a `$derived` in the
  page, over both stores.

## What is awkward

- Every change costs a full read of the window, which grows with each
  "Load older"; the whole array is replaced, and Svelte re-diffs every row
  by key.
- A message change reads twice: the chat's window, and the chat list on its
  `chats` event.
- A write's own load and the load its event triggers overlap; `load()`
  coalesces them into one more read.
- Events are assumed not to be lost: nothing recovers from a dropped one.
