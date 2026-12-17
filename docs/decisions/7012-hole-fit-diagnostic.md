## #7012 - a hole wall that misses its fit is named, not dropped silently

**What was decided.** Hole recognition (`crates/motion/src/drilling/recognize.rs`,
`classify`) names a wall component when its circle fit misses `FIT_TOL`
(0.02 mm) but the wall is still near round: the worst vertex residual is at
most `NEAR_ROUND` (0.1, `unfitted.rs`) times the fitted radius, the rim spans
`SPAN_MIN`, and the facet vote says the wall faces its own axis (a hole, not a
boss). Such a wall is never stored. `analyze_noted` returns it as an
`Unfitted` record (fitted axis point at the wall top, axis, radius, residual),
and Detect holes (`operation/material_holes.rs`) puts its sentence into
`skipped`, the list that the MCP `detect_holes` reply and the UI status line
already show. With no hole left, the sentence is in the refusal text too.
Only the concave pass (`convex == false`) of `analyze` reports; the boss pass
discards its misfits. A filter on Detect holes does not remove these notes:
a wall that missed its fit has no trusted diameter or hole type to filter on.

**Why.** A drill operation must not miss a hole of the part in silence (Prime
Directive: log diagnostics, never hide them). A wall within `FIT_TOL` takes the
unchanged path, so every fitted hole keeps its centre bit for bit
(`fitted_holes_keep_their_centres_bit_for_bit`). The circle of a misfit is used
only for the note; no centre is moved or guessed.

**Considered and dropped.**
- Name every component that fails the fit. Dropped: a racetrack slot, a flat
  wall and a boss also fail it, and a note on each would hide the real misses.
- A fixed residual bound in mm in place of `0.1 x radius`. Dropped: a slot's
  racetrack residual grows with its size, so a bound relative to the radius
  separates "nearly round" from "not round" at every hole size.
- A `tracing::warn!` only. Dropped: it does not reach the user.
- A new field in `DetectedHoles`. Dropped: `skipped` already carries the
  "named, not stored" holes to MCP and to the UI; a new field changes three
  destructuring sites for no gain.

**Cost to change later.** Low: `NEAR_ROUND` is one constant, and the note
text is one function (`Unfitted::note`).
