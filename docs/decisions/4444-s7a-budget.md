## #4444 - scratch budget and batch thread count of the kernel guide runner (slice S7a)

Date: 2026-12-15. Taken unattended by the qsmits worker for slice S7a of
the reviewed #4444 plan. It does the two conditions that the S6 review set
for S7: no parallel production caller without the memory budget (owner
decision O6, #4444 comment 7697672082), and the thread count of a job
inside a Regenerate batch (plan section (f) Threads). S7 itself waits for
a kernel 2D Pocket recipe, #4878, #4879 and #4648 (#4444 comment
7717497141). The old 2D planners stay serial (O8).

**What was decided**

1. A process budget `SCRATCH` of `SCRATCH_BUDGET` = 128 MiB (O6)
   (`crates/motion/src/machining2d/kernel_budget.rs`). Before each window,
   `ThreadedParts` reserves the extra scratch of its threads: `item * (k - 1)`
   bytes for `k` threads, because the serial loop already holds one item.
   It takes the most threads that fit, down to one. One thread reserves
   nothing, so the budget never refuses a guide and never changes one. The
   reservation is released when the window ends, also on a refusal, a
   cancel and an unwind (drop).
2. The estimate of one item is `item_bytes`: the vertices of the centre,
   the part walls and the stock edge of the region, times
   `BYTES_PER_VERTEX` = 4096 (saturating). This is an initial, high
   estimate. S8 measures the peak scratch and sets the number.
3. `ring_guide` uses the process budget and the estimate of its region.
   `ThreadedParts::new` keeps no estimate (0 bytes for each item);
   `ThreadedParts::sized` sets a budget and an estimate.
4. `RegenerateRound::finish` and `finish_watched` run their jobs through
   `parallel::batch_map`. In a round with at least two jobs, it sets a batch
   task mark (`parallel::BatchScope`, `parallel::in_batch`) on each job's
   thread. On a marked thread, `map_parts_with` and `ThreadedParts` use one
   thread. A single-job round and a standalone generation keep their
   configured thread limit (0 means the size of the pool).
5. `parallel::batch_tasks_run` counts the batch tasks (a diagnostic that
   only adds). The app pin uses it.

**Why**

A round with multiple jobs schedules whole jobs on the shared pool. If
an inner call also asks for the pool, a blocked caller can steal a different
batch job and finish it before its own window returns (S6 review, nit 7).
Keeping each job's parts on its own thread preserves the scheduling of
whole jobs in these rounds.

The kernel gives the runner no size of an item (S6 decision file). The
vertex count of the region is a bound that is available, and it grows with
the size of the rings of one index.

**Considered and dropped**

- A budget that refuses the guide when it is full: the serial run is the
  established route, and a refusal would make an operation fail only
  because other work runs.
- A thread count from a pool size check in the batch (serial only when
  enough outer jobs run): it needs the count of running jobs. One thread
  for each batch job is simpler, and the measurements of S8 can change it.
- The mark through `map_parts` threads: inside a batch, `map_parts` runs on
  the caller's thread, so the mark is always on the thread that calls the
  runner.

**Cost to change later**

Small. The budget is one motion module. `BYTES_PER_VERTEX` and
`SCRATCH_BUDGET` are constants. The batch mark is one scope in
`batch_map`.
