## #4895 - K0 rev 3 text follows the measured helix and closing-loop rules

**Decided.**

- The design `docs/design/path-kernel-k0-rev3.md` now says what the maintainer
  measured on his reference programs (2026-12-17) and what step a1 does
  (`crates/pathkernel/src/entry/helix_exact.rs`, law `helix_entry`):
  - 4.4: the helix ENDS at the spiral start S and STARTS `n` x 180 degrees
    before it; the last Z is the floor exactly; the flat circle is two whole
    half arcs S, S + 180, S. There is no shorter last half-turn.
  - Q8 (table in the questions section): answered by the above; the old
    "last half-turn of the flat circle is cut short" is superseded.
  - 3.1 (control 1): the spiral ends with a full 360 degree lap on R (two
    180 degree arcs), not a half turn; a lead-out arc follows in the finish
    stage. Control 2 and any non-circular wall: the closing path follows the
    contour (G1 polyline and the R4 G2 corner arcs); no circular lap.
  - Q2 row and the "Morphing spiral" output row (design, strategy tables): the same closing-loop text.
- `docs/decisions/4895-controls-pin-the-step.md`: the half-turn closing-loop
  sentence is struck through and points here. The step-per-turn decision
  (Q1) is unchanged.
- The spiral pins stay the design formula `r = r0 + (R(phi) - r0) * t` and
  the step limit (at most the step per turn). No per-quarter number and no
  turn count is pinned.

**Why.**

- The maintainer's measurement made the Q8 text and the half-turn closing
  loop stale. `4895-a1-exact-helix.md` already records the helix rule and
  says the design file was not changed in its PR; this PR changes it.

**Dropped.**

- Leaving the stale text with a pointer only: the design is the spec that
  step authors read first, so it must be correct.
- Reconciling "about 12.5 turns" with 12 turns plus a full lap: the issue
  says "about"; the law pins the step, not the count (Q1).
- `4895-helix-half-turns.md` is left as written (history); this file and
  `4895-a1-exact-helix.md` supersede its Q8 paragraph.

**Cost to change later.** Low. Text only; no code.
