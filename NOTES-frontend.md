# tanstack-query-patch

Shows the **patch** pattern with TanStack Query: each event is reduced into the cached query result with `setQueryData`, instead of reading again. It uses `@tanstack/svelte-query` 6.4.10 (the runes adapter,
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

Components call `createQuery(() => chatsQuery())` and `createInfiniteQuery(() => messagesQuery(id))` directly and get the
client with `useQueryClient()`. The writes are plain functions rather than
`createMutation`: they need no pending or error state in the UI here, and a
plain function keeps read-your-writes in one place, beside the queries.

- **Key factories:** `profileKeys.mine()` → `['profiles', 'mine']`; `chatKeys.list()` → `['chats', 'list']`; `chatKeys.messages(id)` → `['chats', id, 'messages']`.
- **Queries:** `myProfileQuery()`, `chatsQuery()`, `chatsByActivityQuery()` (the list with `select`) and `messagesQuery(id)`, an `infiniteQueryOptions`.
- **Writes:** Each sets what its command returned into the cache, as the event it will become, with the same function the events use, before resolving.
- **Events:** `listenToProfileEvents(client)` and
  `listenToChatEvents(client)` are registered once, for the app's life.
  Each event is reduced into its cached result with `setQueryData(key, old => old ? reduceX(old, event) : old)` (`reduceChats`, `reduceMessagePages`); with nothing cached yet (an event before the first load) it invalidates the exact key instead. The chats listener follows membership: a chat joined is followed (its
  `chat:<id>` listened to), a chat left unfollowed and its messages
  removed. A chat is also followed the first time its messages are read.
- **Listen before load:** each query function first awaits its feature's
  listener registration (`profileEventsListening`,
  `chatEventsListening`, `followChat(id)`), then reads. No event can
  fall between the read and listening.
- **Reading again:** every invalidation goes through `readAgain`
  (`ui/src/lib/read-again.ts`): `cancelQueries`, then `invalidateQueries`.
  An event that arrives during a query's first read, before it has data,
  would otherwise be lost: `invalidateQueries` joins that read in flight,
  which may have read before the event, instead of starting another. One
  e2e run showed it, a deleted message still on screen.
- **Glue:** profiles 62 lines, chats 46 + 65 + 89 + 85 (queries, mutations, events, reduce), `read-again.ts` 11, plus the client in the layout. Nothing in Rust of its own.

The e2e spec passes (9 of 9 steps, three runs in a row).

## Paging and live updates

`messagesQuery(id)` is an infinite query whose pages are the backend's
`MessagesPage`s: up to 10 messages, newest first, and the sort-key range
`[from, to)` they cover. The first page is the newest (`initialPageParam:
null`, an open `to`); each next page is read up to where the last one
starts (`getNextPageParam: page => page.from`), so the pages tile the chat.
`from` is `null` once a page reaches the chat's first message. "Load older"
is `fetchNextPage()`; `hasNextPage` shows the button.

Events never invalidate the messages once pages are cached:
`invalidateQueries` on an infinite query reads every loaded page again, one
after the other, each from where the previous one starts. Instead
each event is reduced into the pages (`reduceMessagePages`):

- **Created:** inserted by its sort key into the newest page whose oldest
  message is older than it, which is the newest page unless it arrived
  late. Deduplicated by id, so an event for a message already held (the
  write's own, applied first) replaces it.
- **Edited:** replaced by id in whichever page holds it.
- **Deleted:** removed by id from whichever page holds it.
- **Older than every page:** left out unless the pages reach the chat's
  first message. The next page reads it in its place.

The pages stop being 10 each as soon as anything changes: the newest grows
with every message, and a delete shrinks its page. Each page's range is
settled by the backend when it is read, not derived from its length later,
so a delete in a full last page does not hide "Load older".

The frontend holds no versions, so a command's returned value set after a newer peer event for the same object overwrites it until that object's next event.

## Pinned defaults

| Option | Value | Why |
|---|---|---|
| `staleTime` | `Infinity` | Data only changes through events and writes, which say so |
| `retry` | `false` | A failed read shows its error instead of being tried again silently |
| `refetchOnWindowFocus` | `false` | A desktop window regaining focus says nothing about the data |
| `refetchOnReconnect` | `false` | Reads go over IPC, not the network |

## Derived state

- **In a store:** `messagesQuery`'s `select` flattens the newest-first
  pages and reverses them into the order the chat shows, oldest first.
- **Across the chats:** `chatsByActivityQuery()` is the list with `select:
  byActivity`, ordered by each chat's last message. Every message change
  upserts its chat on the `chats` handle, so the list updates whether the
  chat is open or not.
- **Across features:** the greeting is a `$derived` over two
  `createQuery` results in the home page.

## What is still implicit

- Garbage collection: a query nothing reads is dropped after `gcTime` (5
  minutes by default) and read again on its next use.
- Structural sharing of equal results, and deduplication of reads of the
  same key.
- Events are assumed not to be lost.

## What is awkward

- The reducer over pages is the most code on the branch: TanStack Query
  has no notion of inserting into an infinite query, so pages are just
  arrays it hands back.
- `refetch()` or an invalidation of the messages would read every page
  again, sequentially; the branch avoids both, which is easy to undo by
  accident.
- After changes the pages no longer match what the backend would return
  for their ranges, which only matters if something ever refetches them.
