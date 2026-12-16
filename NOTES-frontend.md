# tanstack-db-invalidate

Stacked on `tanstack-db`. Shows **fine-grained invalidate**: the same
normalized collections, membership following, live queries and
components, but a project's events no longer say what changed, only which
task did, and the frontend reads that one task again.

- **Backend (this branch only):** a `project:<id>` Tauri event carries
  `{ taskId }`, the same for an added, changed or removed task. The base's
  `task(project_id, task_id)` command returns that task as this node
  has it now, or `null` if it is gone. Projects and profile events are
  unchanged.
- **Tasks sync:** per joined project, it listens first and then loads all
  that project's tasks once. Each event then reads its one task again and
  writes it, or deletes it if `task` returns `null`. The frontend never
  interprets a change: no reducer for tasks.
- **Writes:** each task command reads back the task it touched through the
  same `reread`, rather than writing what the command returned. That is
  one path for every change, including deletes (the read returns `null`),
  at the cost of one more IPC call per write.

The e2e spec passes (8 of 8 steps, three runs in a row).

## Left out on purpose

- **Batching:** a burst of events for one project costs one read each.
  Worth adding (collect task ids for a tick, read them in one call) once
  bursts are common, such as when a peer syncs many operations at once.
- **Ordering per task id:** two reads of the same task can resolve out of
  order, and an older read could then overwrite a newer one. Each read is
  of the current state, so the next event fixes it; a per-id guard (keep
  only the newest read's result) is worth adding if that window shows.
- **No reducer for tasks** at all, so the frontend's types for events say
  nothing about what changed.

## Compared with `tanstack-db`

| | `tanstack-db` (patch) | this branch |
|---|---|---|
| Event payload | the whole event (`taskUpserted` with the task, `taskRemoved`) | `{ taskId }` |
| Frontend logic per event | upsert or delete by key | read one task, then write or delete |
| Cost per change | none beyond the event | one IPC read of one task |
| Backend | unchanged events | a narrower event, plus one command |

Events are assumed not to be lost.
