## #4260 - Path kernel K3: the pin names the over moves with the full load record

**What was decided**

- The K3 load pin (`crates/motion/tests/kernel_laws/k3_load.rs`) counts
  the unnamed moves against the full record of the load stage: the over
  places of the control (#4026, `LoadStage::control`) and the over places
  of the link read (#4272, `LoadStage::read_links`). A move the meter of
  #4154 reads above the limit is named when a place of either record is
  within one tool radius of it.
- Both k3 tests wire the plan into the pin: `cuts_path_with` gives the
  cuts-only path that the meter measures, `kernel_plan_with` gives the
  same plan, and `read_links` reads the stay-down links of that plan.
  `kernel_region` in `k4_order_link.rs` is now `pub` for this call.
- The READ table is re-measured. Every row reads 0 unnamed moves. The
  over counts and the worst degrees do not move: the plan does not
  change, only the record the pin consults.
- A new pinning test, `every_over_move_on_the_outside_rows_is_named`,
  asserts that every over move on the Outside rows has a named place in
  the full record. It fails on the baseline and passes with the fix.
- No file of `crates/pathkernel` changes. The link read already names
  these places; the gap was in the record the pin read.

**Why**

- The issue asks that the pin shows 0 unnamed moves on the Outside rows,
  or that each one that stays has a named reason, and that the cause is
  in the K3 decision file.
- The repro (baseline `133be8544`, the test `every_over_move_on_the_outside_rows_is_named`
  with diagnostics) shows the unnamed over moves are on link stretches,
  not on cuts:
  - the air approach of #4254 feeds at depth from the edge band into the
    start of a piece, for example the feed (-31.222, -29.000) to
    (-31.222, -24.999) on the disc;
  - edge-band runs along y = -24.999 connect the west ends of the chords
    of the clipped outer rings (x = -31.222, -28.615, -25.901, -23.041,
    -19.972, -16.583 for the ring radii 40 to 30).
- The meter reads these Feed moves at depth as cuts and flags them above
  the limit. The control of the load stage reads the cuts only, by
  design: `control` runs before the link stage, so the links do not exist
  when it reads (`docs/decisions/4272-kernel-link-load-read.md`, Why).
  `read_links` walks the links on the finished plan and names their over
  places, but it was a separate verdict the pin never consulted. The
  Open list of #4272 names this gap: the K3 pin still counts against the
  records of `control` only.
- The two reads agree on the cuts. At an unnamed position the kernel's
  cut reads are 0.22 to 0.26, under the cap of the stage
  (limit x (1 + PLAN_TOL) = 0.2625), and correctly unnamed. The issue
  text "the kernel read gives ae/D 0.0 to 0.13" is stale: it predates
  #4254, #4269 and #4272.
- Widening the record the pin consults is the smallest change that meets
  the Done line. The reads and the plan stay as they are.

**Readings** (the moved rows, with the cause; pin
`kernel_load_control_round_the_disc_and_the_dog_bone`, row = [over,
worst deg, unnamed])

- disc Inside, constant engagement: [833, 173, 1] to [833, 173, 0]. The
  unnamed move at (-0.212, -20.797) is a stay-down link stretch between
  rings; the link read names it.
- disc Outside, no control: [415, 145, 19] to [415, 145, 0]. Cause: the
  air approaches and the edge-band runs above, named by the link read.
- disc Outside, constant engagement: [344, 122, 81] to [344, 122, 0].
  Same cause.
- dog bone Inside, constant engagement: [581, 173, 1] to [581, 173, 0].
  The unnamed move at (-15.212, -20.797) is the same link stretch round
  the left disc of the dog bone.
- dog bone Outside, no control: [739, 180, 13] to [739, 180, 0]. Same
  cause as the disc Outside rows.
- dog bone Outside, constant engagement: [683, 143, 69] to [683, 143, 0].
  Same cause.
- The two Inside rows with no control keep 0 as before.
  The pinning test fails on the baseline with "disc Outside None: 19
  over move(s) with no named place within 4, first at (-31.222, -24.999)"
  and passes with the fix.

**Considered and dropped**

- Making `read` walk the links: not possible at control time. The link
  stage runs after the load stage, and the links do not exist when the
  control reads (#4272).
- Merging the `LinkLoad` verdict into `Controlled`: it changes the shared
  stage API before the cutover, and no production code calls either read
  yet. The law suite is the consumer of both records.
- Changing the edge treatment of the meter (its rim is r + 0.75 cell,
  4.1875, the kernel edge is r + 0.75 h, 4.15): the reads on the cuts
  agree; the disagreement was never on the cuts.
- The three causes the issue suggests (raster cells on the stock
  boundary, the first read of a piece after an entry, the direction of
  the first feed): the diagnostics rule them out for these moves. The
  over moves sit on the link stretches the meter reads at depth, and the
  kernel cut reads at the same positions are under the cap.
- Keeping the table and adding only the new test: the main pin would
  still report 19, 81, 13 and 69 unnamed moves, and the record would read
  as unresolved.

**Open**

- No production code calls `read_links` yet, as #4272 records. The
  recipe or the switch PR that composes the stages (#4023) must call it
  after the link stage, and its naming record should use the same union.
- The leads of the entry and exit stage are not walked in the link read,
  as #4272 records: a read can be too high, never too low.
- The kernel is pre-cutover: posting stays refused until the switch PR
  (**Path kernel on main**). This change moves no output.

**Cost to change later**

Small. The change is in two test files and this record. A production
naming record can adopt the same union when the switch PR composes the
stages.