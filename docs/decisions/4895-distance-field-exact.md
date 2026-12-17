## #4895 - The island-aware distance field is an exact construction; a grid is only its check

**Decided.**

- The distance stage builds the shortest path map of the clearing region
  from S as exact geometry. The walls are lines and arcs. A shortest path
  bends only at reflex wall vertices and on convex wall arcs.
- Each front g = rho is a chain of exact pieces: arcs about S, arcs about
  a reflex vertex, and involutes of a wall arc. The pieces join with a
  tangent.
- The cut locus is the set of the map boundaries where two paths have the
  same length.
- A fast-marching grid (0.1 mm) is the independent check in the law test
  (agreement within 0.15). It is never the source of a front.
- A work bound limits the count of fronts and pieces
  (`DIST_TOO_MANY`).

**Why.**

- Decision 12 asks for G2/G3 on all curved cutting, within 0.005 mm, with
  no chords on round walls. Exact arcs and involutes give that directly.
  An involute becomes tangent biarcs in the fit stage.
- A grid front is a polyline. Its arc fit would carry the grid error
  (half a cell or more) into the fronts. To meet 0.005 mm the grid would
  need a cell near 0.01 mm: about 10^8 cells for the D100 pocket of
  control 4.
- Control 4 states the field in closed form: `27.63 + 19.2 * w + L` in the
  shadow of the pin. The exact construction gives that form.
- The fronts must be exactly one step apart (control 3: "exactly 1.6
  apart"). The gradient of the exact field has length 1, so this holds by
  construction.
- The grid is still useful as a check, because it does not share code
  with the exact construction (Sethian 1996).

**Dropped.**

- A fast-marching or Dijkstra grid as the source of the fronts: too coarse
  for the arc output, or too large in memory.
- A visibility graph with straight segments only: it cannot wrap a round
  island, so it gives no involutes.

**Cost to change later.** High. The stage is the base of the fronts
strategy and of V-Carve and Trochoidal slot later.
