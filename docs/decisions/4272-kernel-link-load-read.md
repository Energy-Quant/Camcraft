## #4272 - Path kernel: the load stage reads the stay-down links of the plan

**What was decided**

- The load stage has a second read, `LoadStage::read_links`
  (`crates/pathkernel/src/load/links.rs`). It runs on the finished plan,
  after the link stage. It walks the cuts and the stay-down links in plan
  order on the stock raster of the one engagement law (`load/law.rs`): a
  cut clears the stock, a link clears it and is read.
- Each link place above the limit of the stage (`limit x (1 + PLAN_TOL)`,
  as for a cut) gets an `OverLimit` record and is said on the status line.
  There are two reasons: `LINK_FULL_WIDTH` (the whole front of the tool
  cuts) and `LINK_OVER` (above the limit, under full width).
- The result type `LinkLoad` checks law 6 in its constructor, with the same
  check as `Controlled` (one function, `each_named`).
- The read names. It does not slow the feed and it changes no step.
- "Full width" is a read at or above the load of the whole front half less
  one raster cell at each end of the contact arc (`Stock::full_width`). The
  value follows from the cell size of the raster (`CELLS_PER_R`). It is the
  resolution of the read. It is no load limit and it opens no stock.
- `GENERATOR_OUTPUT_VERSION` stays at 3. No production code calls the load
  stage or the link stage yet (the kernel is behind `CAMCRAFT_PLANNER`, and
  the stages are composed in tests only), and the read changes no plan. No
  generator emits other output.

**Why**

- The issue asks that the plan names or slows the full-width approach, and
  that no new constant makes stock open. A name is the smaller change: the
  plan geometry and the proofs of the link stage stay as they are.
- The load stage owns the engagement law and the stock reader. The link
  stage has neither: it proves a link with area geometry against the cuts,
  and has no stock area and no limit. A read in the link stage would be a
  second engagement law (the record "Stage 3" asks for one).
- The load stage runs before the link stage, because it changes the guide
  curves. Thus the links do not exist when `control` runs, and the read of
  the links is its own call on the plan.

**Readings** (the dog bone, Outside; motion pin
`kernel_order_and_link_round_the_disc_and_the_dog_bone`)

- Before: `over 748 worst 180 full 1`, the full-width feed at
  (-2.397, 24.999), no record and no note in the plan.
- After: the same feeds (the plan is not changed), and the plan names one
  full-width link place at (-2.397, 24.999) with the note `load of the
  stay-down links: 1 link place(s) above the load limit ae/D 0.250, the
  worst 1.000 at (-2.397, 24.999): a full-width stretch of a stay-down
  link: ...`. The other three cases name no full-width link place, and the
  measure reads none.
- The read also names link places above the limit that are not full width:
  204 more on the dog bone Outside (the other approaches, worst 0.987),
  and the step from one ring to the next in a pocket (worst 0.991 in the
  disc pocket of the kernel laws). Before, no stage read them.

**Considered and dropped**

- A read in the link stage, with the result on `Hop::Stay`: it needs the
  stock area and a limit in the link stage, and a second engagement law.
- A slower feed on the stretch: the plan has no feed, and the converter
  feeds each stay-down link at the cut feed. A feed rule for links is a
  change of the converter and of the plan type.
- An approach that arrives with less engagement (along a stretch that a cut
  has cleared): at the first piece on a stock edge no cut is beside the
  start, so no such stretch exists there. It needs a new approach shape and
  its proof.
- The reason by geometry ("no earlier cut within the tool diameter", as
  `FRESH_CUT`): an earlier cut can be within that distance behind the tool
  while the whole front still cuts. The read itself says what the front
  cuts.

**Open**

- The leads of the entry and exit stage are not walked. The stock that they
  clear stays material in this read, so a read can be too high, never too
  low.
- Nothing in production calls `read_links` yet. The recipe or the switch PR
  that composes the stages (#4023) must call it after the link stage and
  put its notes on the status line.
- The K3 motion pin (`k3_load.rs`) still counts the unnamed moves against
  the records of `control` only; its table is not changed here.

**Cost to change later**

Small. The read is one module and one method, and no plan type changed. A
feed rule or another approach shape can use the `LinkLoad` records as its
input.
