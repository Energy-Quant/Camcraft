## #7205 - 2D Contour on picked rings reads the stock the program ahead left

**What was decided.** The Selection arm of 2D Contour (picked faces, edges
and loops that close rings) now lowers the stock top of its level law to
the stock that the program ahead left over the rings' reach, as the
whole-part arm does since #5641 (`top_stock::remaining` over
`top_stock::contour_reach`). A faced island top is then no level: the
first level is `Top Z - stepdown`, and its plunge lands on the lead-in.
The reach is the band of one tool diameter plus the radial stock to leave
around the rings (the disc of a tool at `r + leave` from the wall reaches
`d + leave`), so stock that the tool really meets is never left out.

**Why.** The shared law (`cut_levels_under`) already drops the Top Z level
when no stock stands over Top Z. Only the input was wrong: this arm handed
it the raw setup stock top, so the level at Top Z stayed after a Face had
cleared it. That level cut air, took the lead-in, and the first cutting
level started with a stay-down plunge at the wall. With the level gone the
first cutting level is the first level, and it gets the lead-in and the
entry of the operation. The plunge-in-place link between lower levels
(level link Auto, #6548) is not changed: it is the chosen link, and the
issue asks for the lead on the first cutting level only.

**Dropped.**
- Lowering the stock top when the selection also has open runs. A run's
  reach is not the rings' band; reading only the rings could drop a level
  that a run still needs. Such a selection keeps the declared stock top
  (the old ladder: at worst one air level, never a deeper first bite).
- Reading the cover of the whole stock first, as the whole-part arm does.
  The rings' region is known before the first run, so the reach alone is
  read and the path is generated once.
- A new refusal for a lead-in that cannot start the first cutting level.
  The existing entry and dive laws (#1559 carried material top, the dive
  into uncut stock refusals) still judge each entry; no check is loosened.

**Not covered.** The sketch-contour arm and the open-boundary arm keep the
declared stock top (no change). Without a readable prior (no analytic
stock, a tilted frame) every arm keeps the declared top: unknown removal
never counts as air.

**Cost to change later.** One `if` in the Selection arm of
`crates/app/src/operation/generate.rs`; the pins are in
`crates/app/tests/operations/contour_picked_air_level.rs`.
