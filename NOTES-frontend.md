# tanstack-query-invalidate

Shows a **hybrid of patch and fine-grained invalidate** with TanStack
Query, with which messages a chat has kept apart from what each says: an
infinite query of pages of message refs per chat, and a query per message,
read in batches with TanStack Pacer. A new message's ref goes to the page
whose sort-key range covers it, a deleted one is removed, and an edit reads
that one message again. It uses `@tanstack/svelte-query` 6.4.10 (the runes adapter,
`@tanstack/query-core` 5.108.7) and only its documented APIs, laid out the
way TanStack Query's maintainer recommends.

## No stores: the query cache is the store

Unlike the other branches, these two have no store classes and no store
contexts. TkDodo's posts argue that with TanStack Query the `QueryClient`'s
cache *is* the state manager for server state, and that wrapping it in a
second store only duplicates it
([React Query as a State Manager](https://tkdodo.eu/blog/react-query-as-a-state-manager)).
So each feature keeps its own modules, never importing the other's:

| Module | Holds |
|---|---|
| `queries.ts` | a key factory and `queryOptions` factories ([Effective React Query Keys](https://tkdodo.eu/blog/effective-react-query-keys), [The Query Options API](https://tkdodo.eu/blog/the-query-options-api)) |
| `mutations.ts` | the writes, as plain functions taking the `QueryClient` |
| `events.ts` | the Tauri events, wired into the cache once, from `+layout.svelte` ([Using WebSockets with React Query](https://tkdodo.eu/blog/using-web-sockets-with-react-query)) |

Components call `createQuery` and `createInfiniteQuery` directly and get
the client with `useQueryClient()`. The writes are plain functions rather
than `createMutation`: they need no pending or error state in the UI here.

- **Key factories:** `profileKeys.mine()` → `['profiles', 'mine']`;
  `chatKeys.list()` → `['chats', 'list']`; `chatKeys.pages(id)` →
  `['chats', id, 'messages', 'pages']`; `messageKeys.one(messageId)` →
  `['messages', messageId]`, top-level, as message ids are unique across
  chats. Messages are keyed apart from the chats' pages so that no
  invalidation of one reaches the other by prefix match, and so that a
  message has one entry in the cache wherever it is shown.
- **Queries:** `myProfileQuery()`, `chatsQuery()`,
  `chatsByActivityQuery()` (the list with `select`),
  `messagePagesQuery(id)` (an `infiniteQueryOptions` of
  `get_message_page`) and `messageQuery(messageId)` (`getMessage`, batched
  into `get_messages`; `null` once deleted).
- **Listen before load:** each query function first awaits its feature's
  listener registration (`profileEventsListening`, `chatEventsListening`,
  `followChat(id)`), then reads.
- **Reading again:** every invalidation goes through `readAgain`
  (`ui/src/lib/read-again.ts`): `cancelQueries`, then `invalidateQueries`.
  An event that arrives during a query's first read, before it has data,
  would otherwise be lost: `invalidateQueries` joins that read in flight,
  which may have read before the event, instead of starting another.
- **Membership:** the chats listener follows a chat joined (its
  `chat:<id>` listened to) and unfollows a chat left, removing its
  queries.
- **Glue:** profiles 55 lines, chats 71 + 70 + 98 + 53 + 40 (queries,
  mutations, events, reduce, message-batcher), `read-again.ts` 11, plus
  the client in the layout. Nothing in Rust of its own.

The e2e spec passes (9 of 9 steps, three runs in a row).

## Paging and live updates

**Which messages: pages of refs.** `messagePagesQuery(id)` is an infinite
query at `['chats', id, 'messages', 'pages']` whose pages are exactly what
`get_message_page` returns: the sort-key range `[from, to)` a read covered
(`from` inclusive, `to` exclusive, `null` open) and the refs, `{ id,
sortKey }`, of the messages in it. The newest page is read with an open
`to` (`initialPageParam: null`); each next page up to where the last one
starts (`getNextPageParam: page => page.from`). The backend settles each
page's `from`: its oldest message's key if the page is full, `null` once it
reaches the chat's first message.

**What each says: one query per message, batched.** A row reads
`messageQuery(id)` at `['messages', id]`, whose query function is
`getMessage(id)`: an `AsyncBatcher` from `@tanstack/svelte-pacer` 0.2.0
(the version TanStack Query's Svelte batching example uses), with `wait:
0`, queues the id with a deferred, and every id queued in one tick goes out
as one `get_messages` call, deduplicated; each deferred resolves with its
message, or `null` if it was missing or deleted, and all reject together if
the call fails. This follows that example. A page of 10 rows costs one call,
not 10.

**One writer per entry.** A page's read writes only the page, and a
message's read only the message: no query function seeds another query.
So there is no race between a page's seeding and a newer read of a message,
and no need to skip seeding from a cancelled read; that is gone by
construction. The cost is two round trips when a page loads: the page of
refs, then one batched read of its messages.

**The pages tile the key space.** Each page ends exactly where the next
one starts, and the newest is open-ended, so every sort key from the oldest
loaded page's `from` up is covered by exactly one page: no gaps, no
overlaps. The frontend computes no ranges; it only reads the ones the
backend returned.

**Placement is exact.** A created message's ref goes to the one page whose
range covers its key (`placeRef`, one `findIndex`), and is appended there;
its row then reads the message through the batcher. A message that arrives
late, from a peer that wrote it a while ago, goes to the older page that
covers it, not to the newest. One older than every loaded page is left out:
the next page, when "Load older" reads it, covers it. One already in its
page changes nothing. Order is not the pages' job: `select: sortedRefs`
flattens the refs and sorts them by the backend's comparator. `sortedRefs`
is a module-level function, since TanStack runs `select` again when the
data changes or when `select` is a different function.

**The cursor cannot drift.** The next page is read up to a page's `from`,
a sort key settled when that page was read and never changed after:
deletes and late messages change which refs a page holds, not its range.

| Change | What happens | Reads |
|---|---|---|
| a page loads (first, or "Load older") | its refs; then its rows' messages | one `get_message_page`, then one batched `get_messages` |
| a message created (an event, or this node's own create) | its ref appended to the page covering its key; its row reads it | one batched `get_messages` |
| a message edited | its `['messages', id]` invalidated | one batched `get_messages` |
| a message deleted | its ref removed from its page; its `['messages', id]` removed | none |
| a chat renamed, joined or left, or any message change (its `chats` event) | the list invalidated | one `chats` read |

- **Why not invalidate the pages:** `invalidateQueries` on an infinite
  query reads every loaded page again, one after the other.
- **Later, one page by range:** since a page is a range, it could be read
  again on its own with `get_message_page(chat, from, to)` (no limit),
  for example after a dropped event; nothing does this yet.
- **The simpler alternative** is one window query per chat, the newest N
  messages read in one call and read again on every created or deleted
  message: no refs on the client, but each change costs a read of the whole
  window, O(N) as "Load older" grows it.
- **Edits don't move a message:** its key never changes.
- **Writes** apply the same changes as their events: a create places the
  returned message's ref, a delete removes; an edit awaits its
  invalidation. A created message's text shows once its row's batched read
  lands, a moment after the create resolves.

## Pinned defaults

| Option | Value | Why |
|---|---|---|
| `staleTime` | `Infinity` | Data only changes through events and writes, which say so |
| `retry` | `false` | A failed read shows its error instead of being tried again silently |
| `refetchOnWindowFocus` | `false` | A desktop window regaining focus says nothing about the data |
| `refetchOnReconnect` | `false` | Reads go over IPC, not the network |

## Derived state

- **In a store:** `messagePagesQuery`'s `select` flattens the pages of
  refs and sorts them by `sortKey` into the order the chat shows, oldest
  first.
- **Across the chats:** `chatsByActivityQuery()` is the list with
  `select: byActivity`, ordered by each chat's last message. Any message
  change invalidates the list through its `chats` event, open chat or not.
- **Across features:** the greeting is a `$derived` over two
  `createQuery` results in the home page.

## What is awkward

- A page costs two round trips: its refs, then its messages.
- `select` sorts every ref on each change of the pages; fine for the
  hundreds of messages a chat window holds.
- A message edited elsewhere costs one read here, where its event already
  carried the new text.
- Garbage collection: a message query nothing reads is dropped after
  `gcTime` and read again on its next use. Leaving a chat removes its
  pages; its messages' queries, keyed apart, are left to garbage
  collection.
- Events are assumed not to be lost.
