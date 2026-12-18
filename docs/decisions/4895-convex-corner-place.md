## #4895 - One convex corner place for each guard that the corner round touches

**Decided.**

- A sharp convex vertex of the clearing region is a vertex where its
  interior angle is below 180 deg (opposite an inside corner of the
  finished wall).
- A strategy can round such a vertex with a corner round rho_c (the spiral
  boundary of control 2: R2, from the "Pass criteria" comment on #4895).
  The corner sliver is the part of the clearing region between the sharp
  vertex and the corner-round arc.
- The convex corner place is the set of points within one tool radius of
  the corner sliver. With rho_c = 0 it is the disc of one tool radius about
  the vertex.
- Every guard that the rounding touches uses this one place:
  - `SPIRAL_NOT_STAR`: the uncovered area is counted outside the places
    only.
  - The leave upper bound (Q13) and `FINISH_UNCLEARED`: leave + 0.005
    outside the places; the corner rest bound
    `(leave + rho_c) / sin(theta / 2) - rho_c` + 0.005 inside them.
  - The floor check after clearing: 0 mm2 of reachable floor not cut,
    away from the places (the Pass criteria: "0 mm2 floor not cut away
    from convex corners").
  - The floor check after the finish lap: 0 mm2 of reachable floor not cut,
    the places included. The finish lap takes the rest.
- The load place of Q16 (`4895-load-limit-check.md`) is a different term.
  It names the inside corner of the finished wall (concave as seen from
  the tool), and its place is the disc of one tool radius about the
  opposite convex vertex of the clearing region. It exempts only the
  material reading of the load limit. The two terms sit at the same
  vertices; the convex corner place is larger when rho_c > 0 and exempts
  the guards above, not the load reading.
- Controls: control 2 and control 3 have six places (the T corners at
  (+-45.8, 45.8), (+-45.8, 24.2), (+-10.8, -45.8)). Controls 1 and 4 have
  none: their clearing boundaries are circles with no sharp convex vertex,
  so the rule changes nothing there.

**Why.**

- Review of PR #7428 (finding 1): the corner round of the Pass criteria
  was not carried into the guards. Control 2 as specified failed three
  guards of the design itself, and decision 15 makes the controls a
  required gate test.
- A numeric probe of control 2 (read-only geometry; the spiral taken to
  sweep the whole rounded region; grid 0.1 mm):
  - `SPIRAL_NOT_STAR` area: 5.04 mm2 before (exact 5.15), 0.000 after.
  - Rest on the finish lap: 1.111 at the corners before (limit 0.205);
    after, 0.200 outside the places and 1.111 inside (bound 1.111).
  - Floor after clearing: 25.8 mm2 not cut before; 0.000 away from the
    places after. After the finish lap: 0.000.
- One place for all guards makes them agree. A guard with its own corner
  rule would pass a plan that another guard refuses.

**Dropped.**

- Exempt the corners in each guard by its own rule: the guards drift.
- Measure the guards against the rounded region only: then a strategy with
  no round (rings, fronts) would hide a missing corner cut.
- Drop the corner round of the spiral: the Pass criteria ask for it.
- Merge the place with the load place of Q16: the load reading and the
  leave guards need different areas when rho_c > 0.

**Cost to change later.** Medium. Four guards read the place. A change of
the definition moves their readings together.
