## #7122 - Two straight descents cross only where they meet at one depth

**Decided.** The crossing law (a) of the verifier (`camcraft-sim`
`verify::crossing`) reads two straight descending feeds (each one chord, its
move from end to end) whose Z bands overlap as crossing only when, at their
one XY meeting point, their depths are within `DESCENT_DEPTH_TOL` = 5e-3 mm.
Planar pairs keep the one-plane rule. Arcs (several chords that carry the
move's Z ends) and near-parallel pairs (sine of their angle under 1e-3, where
the meeting point cannot be read along the chords) keep the old whole-band
rule. The law checks that the move is straight (no arc), so an arc short
enough for one chord also keeps the band rule.

**Why.** On a plate with bosses and raised strokes, a 3.175 mm rest pass
(3D Pocket, `rest_rough`, offset rings or adaptive, helix entry that stands
down to a ramp, stepdown 0.635) was held for 4 crossings. Its first
rest-level ramp ran in air along a channel that the rough levels' ramps had
already cut lower. It crossed their short side legs 0.26 to 0.32 mm above or
below them at the meeting point. The old rule flagged any overlap of the two
Z bands, wherever on the moves the depths lay. Two planar feeds on different
planes were never flagged. A descent is at one depth at each XY point, so
the depth that it shares with another feed is the one where they cross. The
tolerance is the verifier's own cutting tolerance (5e-3 mm, cited at
`CROSSING_TOUCH`). A larger value flags more pairs, so the reading stays on
the strict side of rounding.

**Dropped.**
- A generator change in the 3D Pocket rest leg (no rest-level ramp over
  track that an earlier level already cut). It is larger, it touches the
  shared ladder, and it would not change the verdict on other paths that
  have the same shape.
- A generate-time warning that only names the crossing. The post stays held
  for a path that cuts nothing twice at one depth.
- Per-chord Z for arcs. `Move::chords` does not say where each chord lies
  along the move, so an arc keeps the band rule.

**Not fixed here.** At stepdown 0.508 the same plate keeps 3 crossings
(offset rings and adaptive). A rest-level ramp rides onto an earlier ramp's
track at the same depth (within 0.0025 mm) and leaves it on the other side.
The law reads this correctly as a crossing at one depth (#1134
pass-through). The fix for that is in the generator. The issue's own 100+
crossings and its gouge were not reproduced on this fixture.

**Cost to change later.** One predicate in
`crates/sim/src/verify/crossing.rs` and one function and its constants in
`crates/sim/src/verify/crossing_meet.rs`. The bucketed law and its all-pairs
reference share the predicate, so they cannot disagree.
