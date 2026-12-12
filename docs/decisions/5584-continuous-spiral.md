## #5584 - Rotary Flow spiral: one continuous curve between the two edges

**What was decided.** On a FULL band - both picked guides wound the same whole
number of turns and the band's seam ends standing within one stepover - the
`Spiral` link style machines the band as ONE continuous curve: revolution m
walks the band's place u from 0 to 1 at cross fraction (m + u)/spans, so each
full revolution advances one stepover of the band's own division across the
band, theta circulates one way, the curve enters on the first edge's guide
point and leaves on the second edge, and there is no lap seam, no link move and
no wrap the long way round. Where the pair does not close exactly (a picked
edge loop the mesher left open by less than the stepover), the curve rides the
surface across the gap the short way forward, every crossing station pushed
out by the same oracle and proved by the swept-ball guard. On an open pair,
and under the new `SpiralLap` style, the #5084 lap+link seam ramp stays as it
shipped. The `Spiral` style is the default behavior for full bands; the
revolution parts' helix rides are fitted into G2/G3 arcs in the axis's own
plane where the stations allow, straight chords everywhere else.

**Why.** The maintainer's report on the 8051d9fd2 build: the shipped lap+link
spiral "wraps the long way around the part ... does a lap around, spirals back
the opposite direction to the next level, then wraps around, and repeats ...
that ends up making it leave a little gap in one spot that never gets cut".
The design is the one the issue carries: the developed band's integral curve
with dv/dth = stepover/(2*pi*R), one circulation direction, entry and exit at
the selected edges.

**Considered and dropped.**
- Closing the chain in the unwrap so a near-closed loop reads full exactly:
  too invasive; the seam crossing through the walk (with its depth-cap flag
  every revolution) was noisy; the explicit seam crossing rides the surface,
  keeps theta one-directional, and cuts the gap's ground.
- A finer arc fit with whole-revolution sweeps: the swept-ball guard's
  interpolated-axis drift bound grows with the pose turn a long arc carries;
  the fit caps the sweep so the drift and the arc's own chord dip stay inside
  the chord budget, the same law that spaces the pass chords.
- Replacing the lap+link ramp entirely: it serves open pairs the continuous
  curve cannot (the curve would leave the band); it stays selectable as
  `SpiralLap` and remains what `Spiral` does on an open pair.

**Cost to change later.** The full-band read (same winding, seam gap under
one stepover) is the door: a band whose picked edges are open by more than a
stepover keeps the lap+link. The arc fit's plane read supports world-aligned
axes only; an axis off the world lines emits chords.
