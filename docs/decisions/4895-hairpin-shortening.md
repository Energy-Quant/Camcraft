## #4895 - A hairpin turn-back shortens only along a fixed list

**Decided.**

- The default turn-back is a half circle of radius 2.5: the return runs on
  the front 5 behind the cut front.
- A stroke is too short when the default turn-back, the return and the
  biarc into the next front do not fit in the region with g <= rho.
- Then the stage tries the diameters 4.0, 3.2 and 2.4, in this order, and
  takes the first that fits.
- It never goes below 2.4. If none fits, the stroke is refused
  (`HAIRPIN_NO_ROOM`), and the fronts strategy reports `FRONTS_NO_ROOM` to
  the fallback chain.
- Each shortened turn-back gives one note: the stroke, the diameter and the
  place.
- The values are recipe parameters. They scale with the step: each value
  is the control 4 value times `step / 1.6` (Q5). At the step 1.6 they are
  R2.5, 5, 3.3 and 4.0 / 3.2 / 2.4.
- The wall stop (3.3 in control 4) is the distance from the tool centre at
  the end of the return to the clearing boundary of the island (Q6). It is
  not measured from the finished wall: a tool centre 3.3 from the finished
  pin wall (R15) is at R18.3, inside the R19.2 clearing boundary, and the
  tool would cut the leave and the wall.

**Why.**

- Control 4 uses exactly this list, and 2 of its 80 strokes need it.
- A fixed list gives the same plan for the same input (law L1) and a short
  test.
- 2.4 is 1.5 times the step 1.6. The return then stays behind the last cut
  front by more than one step, so it cuts no new material.
- A refusal at the end of the list, and not a smaller turn, keeps the
  engagement in the turn under the load limit.
- Scale with the step (Q5): the turn-back and the return keep the same
  number of steps behind the front for each step. Then the rule "the
  return stays behind the last cut front by more than one step" holds for
  each step, not only for 1.6.
- The clearing boundary as the reference of the wall stop (Q6): the stages
  plan the tool centre in the clearing region, so each distance of a stage
  is a tool-centre distance to that region.

**Dropped.**

- A continuous search for the largest diameter that fits: the plan moves
  with small changes of the input, and the law test gets harder.
- A straight return (a zero radius turn): it reverses the tool in place and
  breaks the tangent rule.
- Skipping a short stroke: it leaves uncut floor.
- Fixed values in mm (Q5): with a larger step, 2.4 is less than 1.5 steps,
  and the return could cut new material.
- Scale with the tool diameter (Q5): the load limit is in steps, not in
  tool diameters.
- The wall stop measured to the tool edge or from the finished wall (Q6):
  the first gouges (see above); the second mixes two references in one
  stage.

**Cost to change later.** Low. The list is a recipe parameter.
