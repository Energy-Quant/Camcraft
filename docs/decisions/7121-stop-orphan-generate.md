## #7121 - a generate whose operation is deleted stops (item 2, partial)

**Decided.**
- On the stdio MCP server, a call that leaves no operation with the name of
  the running `generate` (a delete, an undone add, a rename) stops that
  generate. The session sets the worker's cancel flag. It answers the
  waiting `generate` call at once with a refusal by name
  (`generate: <name> - stopped: the operation was deleted or renamed while it generated`),
  after the answer of the call that removed the operation. A line
  `not generated: A, B` names the queued operations that the call leaves.
- The plane scan of the shank and holder law (`verify/sample_batch.rs`,
  `for_each_grid`) has a stop point: it reads the cancel flag of its job
  one time for each cut plane (`camcraft_sim::stop`). This is the loop that
  ran for hours in the reported case, and it had no cancel point. A
  cancelled worker now leaves it after one plane at most (about 0.1 s in
  the reported case) and frees the worker slot.
- A scan that a stop cut short is not a verdict. The stop is sticky for its
  scope (`stop::cut_short`), and `Staged::finish_cancellable` refuses each
  job whose scan was cut short with the cancel refusal, whatever the job
  built. The check is at the one place that installs the scope, so no code
  path of the job can keep such a result. The scan itself returns no
  finding when it is cut short.
- The law does not change. With no scope, or with a clear flag, the scan
  reads the same planes and gives the same findings (pinned).
- The stopped worker keeps the lane's one worker slot until it ends, as a
  cancelled worker does (#3035).

**Why.** The issue's worker ran on after `delete_operation`, and each later
`generate` was refused until the server restarted. Two causes: nothing
connected the delete to the worker, and the worker's loop did not read the
cancel flag. The first cause alone leaves the lane blocked, because a flag
that no loop reads stops nothing. The same stop point also makes
`notifications/cancelled` and the Cancel button of the window end this
scan.

**Dropped.**
- To free the worker slot while a stopped worker still runs. Then each
  delete could leave one more thread at full load, without a limit.
  `cancelled_workers_keep_the_worker_budget_until_they_finish` pins the
  opposite.
- A new MCP tool that stops a generate. `notifications/cancelled` does
  that already for a client that can send it. A tool is new agent surface
  with its own documents, so it is a separate issue.
- To stop the generate when the operation is edited. The result is
  discarded at the end already; the edit case can use the same hook later.
- A stop parameter through `verify_bodies_with_prior`, `band_reach` and
  `judge`. It changes four signatures and each caller for one reader. The
  thread-local flag is the pattern of `camcraft_motion::cancel`, which
  `camcraft-sim` cannot name (it is the lower crate).
- To install the flag in `camcraft_motion::cancel::Scope`. Then each user
  of that scope must read `cut_short`. The app's one function does both.
- Item 1 of the issue (one sample set for all the heights of an upright
  wall). It changes what the law reads and needs its own proof. It stays
  open on the issue.

**Not covered.** The other laws of the verifier and the generators without
a cancel point still finish their current step before the slot is free.
The session reads the operation by its name, so a delete and a new
operation of the same name in one call do not stop the worker; its result
is discarded at the end, as before.

**Cost to change.** Low. The session hook is one function
(`mcp/background/deleted.rs`). The stop point is two reads in
`sample_batch.rs` and one module (`sim/src/stop.rs`).
