## #5787 - A project load keeps a saved unit rotation's exact bits

**Decided.** Project load (`crates/app/src/project/apply.rs`) puts each
entity's placement back through the new `model::restore_transform`
(`crates/app/src/model.rs`). When the saved rotation is unit to rounding
(the new `is_unit_quat` in `crates/geometry/src/geometry/mod.rs`: finite,
squared norm within `16 * f64::EPSILON` of 1), it lands with its exact bits.
Any other rotation goes through `set_transform` as before: it is re-scaled,
or it becomes identity with a diagnostic. `normalize_quat` and
`set_transform` do not change.

**Why.** The stock stamp hashes the placement bits
(`operation/stamp_stock.rs`, `write_placement`). On load, `set_transform`
re-scaled each saved rotation again. A re-scale of a value that is already
unit can round one bit away, so about one turn in six (14 of 89 stock turns,
17 of 89 part turns in the pinning tests) opened Stale. With the exact bits
back, the opened document is the document that was saved.

**Considered and dropped.**
- Make `normalize_quat` keep a unit input (the fix that the issue proposed).
  It fixes the load, but it changes every caller. The gate showed that it
  moves toolpaths: `setup_align_multiaxis`
  (`turned_multiaxis_contour_routes_drive_chains_through_setup_frame`,
  `turned_rotary_flow_routes_its_band_chains_through_setup_frame`) then
  gives a different start point and a different move count for the turned
  part than for the baked part. That change is outside this issue and under
  the safety floor, so the fix stays on the load path.
- Make `set_transform` keep a unit input: it is the write point of about
  25 commands, with the same reach as above.
- Hash the rotation rounded to fewer bits in the stamp: it hides a real
  rotation change below the rounding, and it changes each stamp.

**Tolerance.** The issue measured at most 4 epsilon after a re-scale. A
worst-case bound of the arithmetic (one rounding in `sqrt`, one in the
division, one in each product and three in the sum) is near 7 epsilon. We
chose 16 epsilon, two times that bound. A rotation that is accepted as unit
scales a point by at most `1 + 3.6e-15`: at 1 m that is under 4e-12 mm.
Unit tests check that each `normalize_quat` output of a 0.01 degree yaw
grid and of 200 000 random quaternions of any scale passes `is_unit_quat`
(`crates/geometry/src/geometry/quat_unit_tests.rs`).

**Cost to change later.** One constant and one call. A smaller tolerance
needs a proof or a measurement that each re-scale lands inside it.

**File shape.** `geometry/mod.rs` (488 lines) and `model.rs` (524 lines)
were above 400 lines before this change. The new unit tests are in their
own file. Each of the two files grows only by its new function. A split of
them is not part of this issue.
