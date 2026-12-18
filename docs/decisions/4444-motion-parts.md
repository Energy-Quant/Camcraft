## #4444 - the motion runner of the kernel's guide work (slice S6)

Date: 2026-12-14. Taken unattended by the qsmits worker for slice S6 of the
reviewed #4444 plan, under the maintainer's answer to M1-M7 on #4444
(accept the recommended option: M3 the scheduling in motion on
`parallel::map_parts_with`, M4 a cancel between the items and through the
caller check) and the owner's answers O2 (automatic thread count, keep the
programmatic limit), O6 (128 MiB initial scratch allowance) and O7 (the
browser stays serial).

**What was decided**

1. `ThreadedParts` (`crates/motion/src/machining2d/kernel_parts.rs`) is the
   motion `PartRunner` of the kernel (slice S5). It runs the work items in
   windows of at most `WINDOW_PER_THREAD` (2) items per thread, each window
   through `parallel::map_parts_with`. An item starts only when each item
   of the windows before it is done. The thread limit is the one of the
   runner (0: the size of the shared pool); `map_parts_with` also bounds it
   by the pool and the item count.
2. The results come back in input order. A refused item keeps its kernel
   `Refusal` in its own slot; the runner gives back the refusal of the
   lowest failing item, as the serial loop does. A panic in an item gives
   the kernel refusal `PARTS_PANICKED` (the reason of
   `parallel::PART_PANICKED`).
3. Cancel: before each item and at each caller check of the kernel (one
   per ring), the runner reads the caller's cancel flag with
   `cancel::check_inner`. A set flag gives the kernel refusal
   `PARTS_CANCELLED`. `ring_guide` reads the flag again when the guide
   ends and then gives `GenError::Cancelled` and no guide. The flag is
   never cleared, so a cancel that an item saw is also seen there.
4. Progress: the runner announces the item count once (`progress::expect`)
   and counts one step for each finished item (`progress::step`). A cancel
   poll counts no step.
5. The browser build (wasm32) runs each item serially on the caller's
   thread (`threads_for`; `map_parts_with` is also serial there).
6. A nested call (inside a batch task on the same pool) uses the same
   shared pool. It makes no new pool and no new thread.
7. S5 review notes, closed here:
   - `WidthPart<'call>` has an invariant lifetime brand, and
     `PartRunner::run` is generic over it. A runner cannot keep the
     results of one guide call and give them back in a different call: that
     does not compile (a `compile_fail` doc test of `guide/parts.rs` pins
     it). The item number check of S5 stays for the order inside one call.
   - The law test `a_runner_that_loses_or_reorders_a_result_is_refused_by_name`
     asserts which cases have two ring indices or more (`MANY_RINGS`), so
     its swap check cannot pass because each case has one item only.
8. No production operation calls the runner in this slice. S7 calls it from
   the first kernel recipe.

**Why**

The plan puts the scheduling in motion and keeps the kernel pure (M3).
Windows of two items per thread balance rings of different size and bound
the work in flight. The slot of each item keeps the kernel's own refusal
(stage, reason, place, fix) without a conversion to `GenError` and back.

**Considered and dropped**

- A byte budget for the 128 MiB allowance (O6) in this slice: the kernel
  gives the runner no size of an item, so a budget here would be a guess.
  The retained results are the output of the guide, which the serial loop
  also keeps. The extra memory of a parallel run is the scratch of at most
  one item per thread. S8 measures the peak scratch on large fixtures and
  sets the budget from the measurement. Slice S7a adds the budget with an
  initial estimate (`docs/decisions/4444-s7a-budget.md`); before it, the
  size of the shared pool was the bound (one item per pool thread).
- A runtime token for each guide call (a counter): it needs a global or a
  per-call value in the kernel. The lifetime brand gives the same law at
  compile time, with no state.
- A serial run for every nested call (inside a batch task): rayon nests on
  the same pool without new threads, so it is not needed. The plan's
  policy for a batch stays open for S7/S8 measurements.

**Cost to change later**

Small. The runner is one module of motion with its tests; the brand is one
lifetime parameter of `WidthPart` and `PartRunner::run`.
