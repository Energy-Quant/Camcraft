## #7035 - The verifier reads a joint under a tenth of the gouge tolerance as one vertex where the walks only touch

**Decided.** Only law (a) of `verify` (`verify_crossed_pairs`) gets this
rule. It reads two chord ends that stand within `VERTEX_SNAP_SHARE * chord_tol`
of each other (0.1 x the gouge tolerance: 1 um at the operation layer's
0.01 mm) as one vertex, and so as a touch, when all of these hold:
- each end has a joined walk past it;
- each of the four rays out of the joint's midpoint is longer than two reaches;
- no ray of one walk comes within the reach of a ray of the other: no far point
  within the reach of the other walk's ray segment, and no angle gap that,
  times the shorter ray, is the reach or less;
- the walks do not pass through each other: B's two rays lie in one sector of
  A's two rays.

In all other cases the law keeps its exact reading. The 1 pm `CROSSING_TOUCH`
law and the #6233 rest law do not change. The generators' check
`crossed_pairs` (and `crossed_pairs_all`) keeps the exact law. This relaxes a
safety check by at most 1 um at a chord joint, in the verifier only.

**Why.** A zigzag 3D Pocket in a shop trial seated the end of one boundary
ring and the start of the next 0.573 um apart. The chord that left the later
ring crossed the first cut of the earlier ring 3 um (one level) and 30 um
(the next level) from that point. Both chords run over floor that both rings
already cut, so no uncut stock is crossed. The verifier held the post for the
two pairs. If B is moved by no more than the reach, both chords share one
vertex, which the law always read as a touch. Where the walks do not pass
through each other, the crossing is an artifact of a displacement ten times
below any deviation that the gouge law accepts.

The near-ray band is necessary. Without it, a walk that passes through the
other one with a short ray, or with a ray almost along the other walk, read
its side wrongly from the midpoint (pre-review case: a walk from above through
a ray of 2.25 um). A seeded property test compares 60 000 random joints with
an exact pass-through oracle (sides read from each walk's own vertex). No
pass-through is hidden.

**Dropped.**
- Widen `CROSSING_TOUCH` (1 pm) to 1 um. That would also excuse a
  pass-through at a near-shared vertex, and #1129 pins a crossing a micron
  through. Dropped.
- Give the generators the same rule. The trochoidal (`adaptive_troch`,
  `adaptive_troch_level`, `adaptive_troch_slice`), trochoidal slot, pocket
  emit and circular helix generators check by `crossed_pairs`. A looser law
  there would turn some refusals into paths. The exact law keeps their output
  as it is, and is stricter than the verifier, which is safe.
- Fix the planner so that both rings share the exact point. The point comes
  from a region boundary that touches itself. The trial part is private, and
  the cause in the region operations is not reduced to a public case. A
  follow-up issue keeps the cause visible.
- A fixed reach in mm. The reach follows the verifier's own tolerance.

**Cost to change.** One constant and one module,
`crates/sim/src/verify/crossing_joint.rs`, used only by
`verify_crossed_pairs` and `verify_crossed_pairs_all` in
`crates/sim/src/verify/crossing.rs`. Pinned by
`crates/sim/tests/gouge_laws/crossing_joint.rs`. The op stamp salt does not
move: the verifier only gets looser, so an old cache can only carry an extra
Crossing warning, and the post stays held until the operation is generated
again.
