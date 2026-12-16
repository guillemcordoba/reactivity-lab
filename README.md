# Reactivity Lab

A small Tauri + Svelte 5 chat app (a profile, chats and their messages)
running a real p2panda node. It exists to explore, ahead of the dash-chat
node refactor:

- how to shape a node's API so it stays simple as the domain grows;
- how to get state that Rust owns into a Svelte UI reactively, including a
  paged message history that updates live.

## Domain

Two kinds of topics, each a type that says what its operations are, so that
neither can carry the other's:

| Topic | How many | Operations |
|---|---|---|
| `ProfileTopic` | one per node, derived from its key | `SetProfile(profile)` |
| `ChatTopic` | one per chat, derived from the chat's id | `Rename { name }`, `CreateMessage { message, text }`, `EditMessage { message, text }`, `DeleteMessage { message }` |

Chat topics come and go at runtime. A node opens one when it creates a chat
or joins it by id, reopens its chats at every start, and closes the topic
when it leaves. Which chats a node is in is local to it and never synced. A
profile stays on the node that owns it. Nodes find each other over mDNS on
the local network.

How writes merge:

- **Order.** Messages are ordered by a sort key taken from the operation's
  header, `"{timestamp:020}-{hash}"`, which is the same on every node. A
  message that arrives late from a peer sorts where it was written, not
  where it arrived.
- **Edits and renames.** The later write wins, by the same key.
- **Deletes.** A delete always wins and leaves a tombstone, so a late edit
  cannot bring the message back.

## Backend

```
crates/chat-node/src/
  lib.rs          the public modules
  node.rs         Node: spawns p2panda and the database, holds every store and open topics
  topic.rs        Topic: what a kind of topic implements
  open_topics.rs  OpenTopics<T>: syncs, applies and publishes the open topics of one kind
  profiles/       one folder per feature, the same three files in each
    mod.rs          the public API: the handle, data types, events
    topic.rs        the topic: its operations and how they are applied
    store.rs        the SQL, and the events a change announces
  chats/
    mod.rs  topic.rs  store.rs
```

A kind of topic is one implementation of `Topic`:

```rust
pub(crate) trait Topic: Clone + Debug + Send + Sync + 'static {
    type Op;     // what goes on the wire
    type Store;  // where its operations are applied
    fn id(&self) -> p2panda::Topic;
    async fn apply(&self, store: &Self::Store, header: &Header, op: &Self::Op)
        -> anyhow::Result<()>;
}
```

- A value of the type is one topic of that kind (`ChatTopic(chat_id)`), so
  `apply` knows which chat an operation belongs to.
- `Node` holds one store and one `OpenTopics<T>` per kind. `OpenTopics` does
  three things: `open(topic)`, `publish(&topic, op)` and `close(&topic)`.
- `publish` publishes the operation and applies it before returning. The
  same operation comes back through the topic a moment later and is applied
  again, which changes nothing.
- A store announces its own changes on a broadcast channel, so an event goes
  out only when a write changed something.
- The crate exposes a public module per feature (`chat_node::chats::Message`).
  Topics, ops and stores stay private.

The domain API is the node and a handle per topic, built on demand:

| Handle | Got from | Reads | Writes | `events()` |
|---|---|---|---|---|
| `ProfilesHandle` | `node.profiles()` | `my_profile()` | `set_my_profile(profile)` | `ProfileEvent`: `ProfileSet` |
| `Node` | | `chats()`, `messages(ids)` | `create_chat(name)`, `join_chat(id)`, `leave_chat(id)` | `chats_events()`, `ChatsEvent`: `ChatUpserted`, `ChatRemoved` |
| `ChatHandle` | `node.chat(id)` | `summary()`, `messages(from, to, limit)`, `message_page(from, to, limit)`, `message(id)` | `rename`, `create_message`, `edit_message`, `delete_message` | `ChatEvent`: `MessageCreated`, `MessageEdited`, `MessageDeleted` |

- A `ChatSummary` is a chat's id, name and last message, so a chat list
  needs no read per chat. Any change to a chat's messages upserts its
  summary on `chats_events()`.
- `messages(from, to, limit)` reads in key space and returns a
  `MessagesPage { from, to, messages }`: the messages with sort keys in
  `[from, to)` (`from` inclusive, `to` exclusive, `None` open), newest
  first. `to` and `limit` page backwards: the newest `limit` below `to`, and
  the read settles `from`, the oldest returned key, or `None` once it reaches
  the chat's first message. `from` and `limit` page forwards the same way,
  settling `to` just after the newest returned, or `None` at the newest
  message. No `limit` reads exactly `[from, to)`. A page read up to where the
  last one starts covers the chat next to it with no gap and no overlap, and
  a message that arrives later falls in exactly one page's range.
- A message is announced as created the first time this node has it, by
  whichever operation brings it, and as edited after that.
- A write is readable as soon as it returns.
- Operations are acked only after they are applied, so a crash replays them.
- `apply` must be safe to run twice on the same operation.
- Events are `Result<E, BroadcastStreamRecvError>`: a subscriber that falls
  too far behind gets `Lagged` and reads again.
- `node.chat(id)` fails if this node is not in the chat.

Two variants of how operations are applied, with identical features on top:

| Branch | How operations are applied |
|---|---|
| `backend-task-per-topic` | Each open topic has a task of its own, and they run side by side |
| `backend-one-at-a-time` | The same tasks share one lock: one operation is applied at a time across all topics |

Each has a `NOTES.md` with what it guarantees and what it costs.

## Frontend

`src-tauri` has thin commands over the handles. A write returns what it
wrote, read back from the node in the command: `set_my_profile` returns the
`Profile`; `create_chat`, `join_chat` and `rename_chat` the `ChatSummary`;
`create_message` and `edit_message` the `Message`; `leave_chat` and
`delete_message` the id they removed. `messages(chat_id, from, to, limit)`
reads a range, `get_message_page` the same range with `{ id, sortKey }` refs
in place of the messages, `get_messages(message_ids)` messages by id across
chats (ids are unique; missing or deleted ones are left out), and
`message(chat_id, message_id)` one message, `null` if it is gone.

`src-tauri/src/events.rs` forwards every handle's events to the webview as
Tauri events, one name per handle: `profiles`, `chats` and `chat:<id>`, with
the handle's event as the payload. Tauri events go to every listener, so it
forwards the events of every chat this node is in, starting a forwarder
when a chat is joined and stopping it when the chat is left. Each feature's
`commands.ts` has a typed listener per handle (`listenToProfiles`,
`listenToChats`, `listenToChat(id)`).

Events are assumed not to be lost. A handle that falls too far behind drops
events; the backend only logs it, and the frontend does not recover.

Each feature is a folder in `ui/src/lib`, importable on its own: `profiles/`
and `chats/` never import each other.

```
ui/src/lib/profiles/
  types.ts          hand-written mirrors of the Rust types
  commands.ts       its Tauri commands and event listener, typed
  store.svelte.ts   ProfilesStore, and its Svelte context
ui/src/lib/chats/
  types.ts  commands.ts  store.svelte.ts
  reduce.ts         reducers: the chat list, and a window of messages, with
                    one event applied; the chat list by activity
```

There are three stores, one per Rust handle, each a plain class (except on
the two `tanstack-query` branches, which have no stores: the query cache is
the store, and each feature has query, mutation and event modules instead):

| Store | Mirrors | Reads | Writes |
|---|---|---|---|
| `ProfilesStore` | `ProfilesHandle` | `myProfile` | `setMyProfile` |
| `ChatsStore` | the node's chat methods | `chats`, `byActivity`, `chat(id)` | `createChat`, `joinChat`, `leaveChat` |
| `ChatStore` | `ChatHandle` | `messages`, `hasOlder` | `loadOlder`, `rename`, `createMessage`, `editMessage`, `deleteMessage` |

`+layout.svelte` creates the profiles and chats stores and puts each in its
own context; they live as long as the app. `chatsStore.chat(id)` returns the
same `ChatStore` for the same chat until this node leaves it, and the chat
page passes it down as a prop. A read is `undefined` until loaded.

A `ChatStore` holds a window of messages: the newest page (10 messages),
and each older page loaded since with "Load older", read up to where the
window starts (its `from`). How a branch keeps that window live is the point of the lab:
each branch's `NOTES-frontend.md` says how paging and live updates combine
in it.

On a live branch, a read listens to its handle and, once listening, loads,
so no event falls in between. Then each branch shows one of two patterns:

- **Invalidate** (TanStack Query's `invalidateQueries`): any event loads
  the read again, and the payload is ignored. A write awaits the command
  and then a load.
- **Patch** (TanStack Query's `setQueryData`): once loaded, each event is
  reduced into the held value, so applying it twice changes nothing. A
  write applies what its command returned, as the event it will become.

Either way, when a write resolves, what it wrote is in the store.

On this branch the stores load once, when created, and never listen: only
this node's own writes reach them, so the e2e spec is expected to fail here
at the first step that needs a peer's change to show up by itself (Bob
seeing the name of a chat he joined).

| Branch | Pattern | A store's read |
|---|---|---|
| `runes-invalidate` | Invalidate | A `$state` field; any event reloads the whole window in one read |
| `runes-patch` | Patch | A `LiveQuery`: listens while read, reduces each event into its value (the newest page and the older pages loaded); components `await` it under Svelte's experimental async |
| `svelte-stores` | Patch | `loadAndListen`, a `readable` store that listens while subscribed and reduces each event in, read with `$store` |
| `tanstack-query-invalidate` | Patch refs, invalidate entities | TanStack Query, no stores: an infinite query of pages of message refs (id, sort key), ordered in `select` by the sort key, and a query per message keyed apart (`['messages', id]`); a created message's ref is appended, a deleted one removed, an edit invalidates only its message |
| `tanstack-query-patch` | Patch | TanStack Query, no stores: an infinite query of pages of messages; each event is reduced into its pages with `setQueryData`, never invalidating them (that would read every loaded page again) |
| `signalium-invalidate` | Invalidate | `loadAndListen`, a Signalium relay that listens while watched and reloads the whole window on each event; writes are Signalium `task`s; bridged into components |
| `signalium-patch` | Patch | The same relay, reducing each event into its value |

All of them are on `backend-task-per-topic` (`signalium-patch` on
`signalium-invalidate`).

Retired, still on the old projects-and-tasks domain and left as they were:
`tanstack-db`, `tanstack-db-invalidate`, `solid-signals`, `graphql`.

## Running

```sh
nix develop
pnpm install
just test-node      # backend tests, including two nodes syncing over localhost
just e2e            # builds the e2e app and runs the spec against two instances
just dev alice      # run the app with its data in .dbs/alice
```

The e2e spec (`e2e/app.spec.ts`) runs two instances, Alice and Bob, on a
network of their own:

1. Alice creates her profile and renames it, and creates two chats.
2. Alice creates 12 messages, sees the newest 10, and loads the older ones.
3. Alice edits and deletes messages.
4. Bob joins both chats by id, sees the newest page of the history and
   loads the rest.
5. Each side's messages, edits, deletes and renames show up on the other
   without any interaction.
6. A message in a chat Alice does not have open moves it to the top of her
   chat list.
7. Alice restarts and still has her profile, chats and messages.
8. Alice leaves a chat, and Bob still has it.

Along the way it checks three derived values, which every branch expresses
in its own library's way:

- **In a store:** the messages in the order a chat shows them, oldest first,
  derived from the newest-first pages it loaded (`ChatStore.messages`).
- **Across a changing set:** the chat list ordered by latest activity,
  derived from each chat's last message (`ChatsStore.byActivity`). It
  updates when a message arrives in any chat, open or not.
- **Across features, in a component:** the home page's greeting, "Alice B ·
  2 chats", combines the profiles and chats stores in the page, so the
  stores stay apart.
