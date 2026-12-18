## #4895 - The controls pin the step per turn, not the turn count (Q1, Q2)

**Decided.**

- The law tests of controls 1 and 2 pin the step per turn (at most 1.6 on
  each of 3600 rays), the continuity of the spiral and the other checks of
  the issue. They do not pin the turn count.
- The test reports the turn count. The count comes from the formula
  `N = ceil(max (R(phi) - r0) / step)` of the design (section 3.1).
- Control 1: the formula gives 12 spiral turns (clearing radius 20.8 =
  25 - 4 - 0.2, r0 = 3). ~~The closing loop on the clearing boundary adds the
  last half turn of the "about 12.5 turns" of the issue.~~ **Superseded
  (2026-12-17):** the closing loop is a full 360 degree lap on R for a round
  wall, and follows the contour for a non-circular wall; see
  `4895-docs-fix-measured-rules.md` and design 3.1.
- Control 2: the body of #4895 says 45 turns, the "Pass criteria" comment
  says about 46. The formula decides the count. Both values say "about".

**Why.**

- Decision 9 of #4895: law tests, not byte-for-byte; small numeric
  differences pass. The count is a result of the step, the r0 and the
  boundary field. The step is the constraint.
- The two texts of #4895 give two counts for control 2. A pinned count
  would fail on one of them for no safety reason.
- The step per turn catches each real fault: a wrong N gives a step above
  1.6.

**Dropped.**

- Pin 45 or 46: one text of the issue would be wrong.
- Pin the count with a tolerance of one turn: it adds a test that the step
  check already covers.

**Cost to change later.** Low. One more assert in the control tests.
