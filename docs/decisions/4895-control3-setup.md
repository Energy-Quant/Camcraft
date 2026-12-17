## #4895 - Control 3 uses the entry and the finish of control 2, and the opening of control 4 (Q3, Q4)

**Decided.**

- Control 3 (the T pocket by edge walking, #7378) uses the entry point of
  control 2: X0 Y28, as a user pick, with the same helix (9 half-turns)
  and the flat circle R3.
- It opens with a confined morphing spiral, as control 4 does, with the
  cap of the design rule (2.5 x the tool diameter: 20 for D8,
  `4895-spiral-cap.md`).
- The fronts run from the radius of the opening to the largest value of
  the distance field, at the step 1.6. The range is a result of the field,
  not an input. The test reports it.
- The finish is the finish of control 2: an S-lead into the CCW contour at
  the 4 mm offset (the tool radius), and an R5 lead-out with a 0.5 lift.
- The law test checks the constraints of the issue: fronts 1.6 apart,
  pure G3 clearing, one hairpin for each front inside the region, the bar
  branch before the stem branch, 0.2 left on the walls.
- The six convex vertices of the T clearing region are convex corner
  places with the corner round R2 of control 2
  (`4895-convex-corner-place.md`). The leave bounds, `FINISH_UNCLEARED` and
  the floor check use them as in control 2.

**Why.**

- #4895 calls control 3 "the same T pocket" as control 2. The same entry
  and finish keep the two controls comparable: only the strategy changes.
- The fronts need an opened area about S before the first stroke. Control
  4 shows how: a confined spiral. One way to open the fronts is simpler to
  test than two.
- Decision 9: a different strategy or a broken constraint fails. The S,
  the cap and the range are inputs and results, not the constraints.

**Dropped.**

- A second seed for control 3: no text gives one.
- Fronts that start at the flat circle with no opening spiral: the first
  strokes would be too short for a hairpin.
- Pin the range of rho: it is a result of the field.

**Cost to change later.** Low. The setup is the input table of one test.
