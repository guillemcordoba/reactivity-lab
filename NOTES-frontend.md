# solid-signals

Shows the **patch** pattern (TanStack Query's `setQueryData`) with Solid
2.0's standalone reactive core, `@solidjs/signals` 2.0.5.

- **Stores:** one plain class per Rust handle, with a Solid `createSignal`
  per read (`undefined` until loaded). The constructor `listen`s to the
  handle's Tauri event and, once listening, loads. Once loaded, each event
  is reduced in through the setter; an event before the first load
  finished loads again. `load()` runs one read at a time, and reads once
  more if asked during one.
- **Writes:** reduce in what the command returned, as the event it will
  become. Solid applies writes on its next `flush`, so the store calls
  `flush()` after each one: when a write resolves, what it wrote is in the
  store.
- **Into Svelte:** `fromSolid(accessor)` (`ui/src/lib/solid.svelte.ts`,
  23 lines) copies a Solid accessor's value into `$state` from a Solid
  effect, created with `createSubscriber` so it runs only while Svelte
  reads it. Solid has no Svelte package, so this is the whole bridge.
- **Listening:** for as long as the store lives: `ProfilesStore` and
  `ProjectsStore` as long as the app, a `ProjectStore` until its project
  is reduced out.
- **Glue:** 57 lines for the profiles store, 207 for the projects
  stores. Nothing in Rust of its own.

The e2e spec passes (8 of 8 steps, three runs in a row).

## Derived state

- **In a store:** `taskCount = createMemo(() => this.tasks()?.length)`.
- **Across the projects' stores:** `totalTasks` is a `createMemo` over
  `this.projects()`, reading each `this.project(id).taskCount()`.
- **Across features:** the home page's greeting is a `$derived` over the
  two bridged reads.

## What is awkward

- A Solid memo created inside another computation is owned by it and
  disposed when it re-runs. Project stores are first asked for from
  inside `totalTasks`, so `project(id)` creates them under the stores' own
  root with `runWithOwner`, or their `taskCount` memos would die.
- Two schedulers: Solid batches writes until `flush()`, Svelte has its
  own. The stores flush after every write so that a write's promise
  resolves with the value in place.
- Every read in a component needs `fromSolid`, including one per list row.
- An earlier version used a Solid async memo over the first load. Its
  setter's behaviour while the first value is still pending was never
  needed here: an event before the first load just loads again.
- The frontend holds no versions, and events are assumed not to be lost.
