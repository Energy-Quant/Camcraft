## #7211 - the power gate reads the depth a pass bites in the stock ahead

**Decided.** When the spindle-power estimate of an operation is over the
machine's limit, the machine check reads it again at the axial depth that
the pass bites in the stock the operations ahead leave
(`crate::cutting_bite`). The pass is charged two shares, each at the
mean chip of its own radial width:

- the floor: the op's own width (`cutting::engagement`: D for the pocket
  and slot ladders, load x D for the adaptive ladders, the stepover for a
  staged face) times the deepest column that the op's own moves lower in
  the grid that `rest::prior_plan` builds (the grid rest machining and
  verify read), never more than the nominal `min(stepdown, flute length)`;
- the wall skin: the thickest stock to leave of the cutting ops ahead over
  this op's own, plus one grid cell, at most the op's own width, standing
  the op's nominal depth, charged its whole area (skin x depth) at the
  mean chip of the skin's width.

The sum is never more than the nominal estimate.

A read that fails (nothing cut ahead, a grid that cannot be built, a path
the column grid refuses) keeps the nominal estimate. The read runs only
for an op whose nominal estimate is over the limit, so a program within
its motor pays nothing.

**Why.** The issue's floor pass removes a 0.127 mm skin but was charged a
5 mm x D slot (60 times too much) and held the post. The stock ahead is
the only input that knows the skin. Each share keeps the ceiling of its
own width (at one width and depth nothing bites more), so the sum stays a
ceiling of what the pass removes.

Review of the first head (two points, both fixed here):

- The skin was turned into a depth as its area over D and then multiplied
  by the op's width, so each op whose width is not D was charged only
  ae/D of the skin: an adaptive at 0.2 D got one fifth (pin: 960 against
  4800 mm3/min for a 0.8 mm skin, 5 mm deep, 1200 mm/min). The skin is now
  charged as its own area.
- The skin was charged at the kc of the full width's chip. A thin skin has
  a thinner chip and a higher kc: 0.8 mm on D 12.7 in 6061 (mc 0.25) is
  1.27 times the full-width kc, 1.15 times the kc at 0.2 D. The skin share
  now takes the kc of its own mean chip, so the claim "a ceiling" is true
  for it too. The reported kc is the area-weighted kc of the two shares.

**Dropped.**

- Dividing the skin area by `ae` (one share at the op's chip): fixes the
  width, but keeps the skin at the thicker chip of the op's width, so the
  estimate is not a ceiling for the skin (point 2 above).
- Returning no read when ae < D (keep the nominal): safe, but each
  adaptive finish pass on a 1.1 kW motor would stay held as before.
- `stepover` as the width of a non-adaptive pocket (the issue's minimum
  "Done means"): the first zigzag row and each inner ring of a rough cut a
  full slot, so this would under-report a real rough. The module's own
  worst-case law says no.
- The sure grid (`simulate_sure`) as the prior: it keeps every cell that
  no one move covers whole, so each pass along a wall reads the full wall
  height and the skin pass is held again.
- A full per-move engagement (swept area of material at each instant):
  a new algorithm, larger than this issue; the depth read fixes the
  reported case with the existing sim.
- 2D Contour: at v0.32.0 `engagement` has no Contour arm, so a contour
  gets no power estimate at all and cannot be held by it. Nothing to fix
  here; a contour estimate is a separate feature.

**Cost to change.** One module (`cutting_bite.rs`) and one condition in
`machine::check_ops`. A finer engagement law later replaces
`bitten` / `power_bitten` without a change to the gate's message or callers.
