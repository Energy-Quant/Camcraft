## #7307 - Index history cuts by XY reach

**What was decided.** A carried-stock region classification and a column
read walk only the history cuts whose XY bounds can meet that query.
The bounds are the union of `Cut::reach` and `cut_current_bounds`. A cut
with no finite XY bound is walked by every query. The hold scan pays
that count, the same cuts it walks: no history, or a history with no
cuts, still costs one read; a history whose cuts all miss the region
costs nothing. The index is a uniform grid (2 mm cells, grown so it
stays at most 4096 cells). A cut that would cover more than 64 cells
is walked by every query. The cache is keyed by `cuts.len()` and is
dropped on clone.

**Why.** #7147 measured the hang: a close nest splits into hundreds of
regions and each region read every cut (about 137,000 on that job), so
the hold check spent `SCAN_WORK_BUDGET` and the post was held as "could
not be judged". The vise on the same job was already judged. Skipping
cuts that cannot meet the region leaves that vise and the #1580 pins
on the same verdicts, and lets the close contact finish inside the
budget. The pay matches the walk, so a spent budget is still a real
stop and never a false "clear".

**Considered and dropped.**

- Charging the full cut list and only skipping inside the loop: the
  budget would still be spent, and the post would still be held.
- A tree instead of a grid: the exact read already lists cuts in tiles.
  A grid of a few millimetres is enough for a region of about a
  millimetre, and it stays a single file.
- Caching the index in a `RefCell`: `History` is shared across threads
  through `Arc`, and `RefCell` would make that `Arc` not `Send`.

**Cost to change later.** The grid lives in
`crates/sim/src/stock_sim/cut_reach_index.rs`. A different cell size
changes which cuts share a cell, not the verdict, as long as every cut
that can meet the query is still returned. The unit of the budget stays
one cut read.
