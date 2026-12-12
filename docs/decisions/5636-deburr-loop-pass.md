## #5636 - Multi-Axis Deburr rides a run through its corners

**What was decided**

1. *A joint at a vertex of a run.* Two neighbouring edge segments are
   joined when their first admitted poses have one axis, their break is
   the same (setback and wedge angle), and their two tip lines meet in
   one point on each pass, with the turn toward the tool or no turn.
   The pass turns at that meeting point (a mitre). It does not go to
   the vertex.
2. *The excuse of a joined stretch.* `deburr_clear` excuses a clipped facet
   polygon inside the tool sweep when (a) every vertex is not deeper than
   the chamfer plane of any joined neighbour within one tool diameter along
   the run (convex intersection), and (b) the whole polygon is covered by
   the union of those neighbours' finite removal prisms and joined corner
   zones (past the end of the first, before the start of the second, inside
   the section of one of the two, no more than one chord from the vertex).
   Coverage is proved by subtracting each convex prism and corner piece
   through halfspace clipping (`facet_clip::covered_by_union`), never by
   testing vertices alone, because the union of prisms around an opening is
   non-convex: a facet spanning a blind pocket floor or corner shelf can
   have every vertex on a wall while its interior sits in the opening. When
   a short closed loop fits inside the neighbour span, the wrap-around joint
   is included too. The two ends of an open span stay closed, as each
   segment end was before.
3. *The cone polyhedron gets the exact support plane toward each
   joined neighbour's chamfer plane.* The 32 circumscribed sides stand
   about 0.01 mm through a plane that the round cone only touches.
4. *A joint counts only while it is ridden on both sides.* The planner
   takes a joint away when one of the two stretches at its vertex is
   not cut with the joined pose, and judges the stretches about it
   again, until each joint that is left is ridden on both sides.
5. *Only the first admitted pose joins.* A pose of the holder escape
   keeps the old law: its own prism, closed at both ends.
6. *The declared break credits the corner.* `EdgeBreakVolume` (crate
   `cl`) declares, for a flat profile, the corner between two caps that
   follow each other at a vertex of the polyline: inside the section of
   one cap, not deeper than the chamfer plane of the other, no more
   than one cap width from the vertex. A closed polyline has that
   corner at its seam too.
7. *Scoped cache stamp salt (#3704).* `crates/app/src/operation/stamp.rs`
   writes a scoped salt (`multiaxis-deburr-loop-5636`) for
   `OpParams::MultiAxisDeburr` only, so a `.camproj` saved before this PR
   reads `OpStatus::Stale` and regenerates without churning unrelated
   operation stamps.
8. *The remaining parts of the report stay with their own issues.* The
   fixture as an obstacle is #5810. The gouge verdict at the end of a
   kept chamfer is #5638. The status of a path with skipped segments
   and the corner that turns away from the tool get new issues (named
   in the PR).

**Why**

- The report: 26.0 mm of a 93.13 mm loop cut, status `ok`. The cause
  (measured, see the issue): the upright cone at the end of a segment
  stands over the break of the next segment, and the old excuse stopped
  at the segment end. Each stretch that touched a segment end was
  refused, and each short arc facet was refused whole.
- An excuse for the next prism alone is not safe. A tip that goes to
  the vertex cuts the next wall too deep by `d (1 - cos turn)`, with
  `d` the distance from the axis to the wall: 0.034 mm at a 15 degree
  turn, the full `d` at a sharp 90 degree corner. A cone whose apex is
  on both chamfer planes, with one axis, is tangent to both planes and
  stays on the outer side of both. Rule (a) makes the check refuse the
  pass without the mitre: the mutation "tip to the vertex" turns the
  loop pins red through the clearance law itself.
- Rule (a) holds for each point of a facet polygon when it holds for
  its corners: the polygon is convex and each chamfer half-space is
  convex. So no point of the part inside the sweep is deeper than a
  chamfer plane of the span.
- Rule 4 keeps the declared breaks and the cut in agreement: no cone
  stands over the break of a segment that the path does not declare.
  The cost is that a clear segment beside a blocked one is skipped
  with it (pinned by `a_segment_beside_a_blocked_one_is_not_cut_into`).
  The skip is named in the path notes, as before.
- Without decision 6 the stock verdict convicts the mitred corner: 488
  gouge cells on the sharp window and 1,220 on the rounded one (0.05 mm
  lattice, tolerance 0.01 mm), up to 0.93 mm deep. The square-ended
  caps do not hold the wedge between their end planes. The credited
  floor there is the higher of the two chamfer planes, so the credit is
  never looser than either cap.

**Considered and dropped**

- *Excuse the neighbour prisms with open ends, bounded by the chamfer
  planes only.* A short neighbour with a free far end would then excuse
  an obstacle past that end. Dropped for the closed prisms plus the
  corner zone.
- *Go round a corner that turns away from the tool in the same piece
  (extend the two tip lines to their meeting point).* The removal there
  is the union of the two chamfers, not the intersection, so it needs a
  different excuse law and a different declared corner. Not needed for
  the closed inner loop of the report. It gets its own issue.
- *Keep the cut of a clear segment beside a blocked one, and excuse its
  cone in the blocked neighbour's prism.* The path would cut a break
  that it does not declare, and `verify` would convict it.
- *A new flag on `EdgeBreakVolume` for the corner credit.* It changes
  each constructor and the project grammar of the record. The credit is
  bounded by both chamfer planes, by the cap sections and by one cap
  width, and it holds no material where the edge goes straight on or
  turns away from the material. So it is given to each flat framed
  break.
- *A new operation status "incomplete" in this PR.* `OpStatus` is
  `Never | Ok | Stale | Failed`, and a new state needs a decision on
  the post gate. It gets its own issue.

**What it would cost to change later**

- The joint law is in `deburr_station::meet` and `deburr_ride`. The
  excuse is `deburr_clear::in_breaks`. A wider join (other poses, a
  turn away) changes those two places and the corner credit of
  `cl::EdgeBreakVolume::joint_spans` together: the declared corner and
  the excused corner must stay the same region.
- The limits are constants: the joined span reaches one tool diameter
  along the run and at most 64 segments on each side; the corner ends
  one chord (one cap width) from the vertex.
