## #7281 - the plunge acquittal reads the columns a half-diagonal inside the disc

**Decided.** `acquit_plunge_by_prior` (law (d3), the feed plunge depth)
reads the prior rest grid through a new private helper,
`prior_plunge_surface`. The helper reads the highest column whose centre
lies within the tool radius less the cell half-diagonal, plus the column
under the tool centre. On a grid coarser than an eighth of the tool radius
(`auto_cell`'s own law, `cell > r/8`) the helper keeps the full-radius read
(`prior_surface`), as before. Before, the acquittal read each column whose
centre lies within the full radius on every grid. The other users of
`prior_surface` (the rapid dive acquittal, the drill and reach laws) do not
change.

**Where the defect was.** The issue names `plunge_depth.rs` and its
footprint. A diagnosis run of the #7212 job (PR #7282 head `38e4c978`,
temporary prints only, not committed) showed a different place:

- The Floor operation's own rest has no cut under the descents, so law
  (d3) reads the stock top (Z 20) and convicts each fed entry. That is
  correct for the operation alone.
- The acquittal by the program ahead then reads the Rough operation's grid
  (cell 0.75 mm). Each surviving descent had one column under its disc at
  Z 20: the column whose edge meets the island face (centre 0.375 mm
  outside the face, 5.62 to 5.75 mm from the tool centre, radius 6). The
  columns farther inside the disc stand at Z 10.127.
- So the acquittal read the wall height through a column at the disc rim,
  and the conviction stood: 3, 3 and 2 findings for the link modes
  `clearance`, `retract` and `keep_down`.

**Why this reading.** The grid holds one height for each cell. It cannot
say where in a cell the material stands. A column at the rim can hold
material that is wholly outside the disc - a wall face that a tangent
descent does not cut is the usual case. A column whose centre is within
`r - cell/sqrt(2)` lies wholly inside the disc, so its material is
material that the descent cuts. The pad is the same half-diagonal that
`prior_ball_surface` uses.

**Why the coarse-grid guard** (review of PR #7425, finding 1). On a large
sheet `auto_cell` takes the span term (2440 / 1023 = 2.385 mm), and with a
6 mm tool the pad (1.69 mm) is more than half the radius: the narrow read
acquitted plunges that bite 1.25 to 2.8 mm into real uncut stock, which
the full-radius read names. A grid coarser than `r/8` does not resolve the
rim, so the safe side is the old read there. The #7281 job (cell 0.75,
r 6, exactly `r/8`) keeps the narrow read.

**The real limit, and the option chosen** (review finding 3). The read
tests column centres, not the columns' far corners. A standing column can
reach up to a half-diagonal plus half a cell inside the rim along a grid
axis (0.53 + 0.375 = 0.9 mm on a 0.75 mm grid) and one cell diagonal on a
grid diagonal (1.06 mm), and stay out of the read. On a grid of at most
`r/8` that is at most about 0.18 r. Material that reaches farther in
stands in a column of the read.

- Chosen: keep the centre read with the half-diagonal pad and state the
  real limit. It is the read that a diagnosis run showed to clear the
  #7281 findings, and the pins prove its limit on both sides.
- Dropped: test the farthest corner of each column against `r` (the exact
  form of "wholly under the disc"). It narrows the limit along an axis to
  about one cell, but the #7281 descent with the column 5.62 mm from the
  tool centre has that column's far edge at 5.995 mm and its corner
  beyond, a reading within 0.01 mm of the rim: the corner test would keep
  or drop that finding on noise, and no run of the #7212 job proved it
  either way. It is a change of one function, if a later issue wants it.

**What stays named.** The pins (`crates/sim/src/verify/prior_plunge_tests.rs`):

- a descent whose rim stops 0.01 mm short of a wall face, over a floor that
  the program ahead cleared, is acquitted (the grid holds the wall height
  one cell past the face, the #7281 reading);
- on the same grid, a descent that bites 1.0 mm into the standing columns,
  stated from where the last standing column ends, stays named (0.9 mm is
  acquitted: the limit above);
- the same tangent descent over a floor that no earlier operation cut
  stays named;
- on a 2440 x 1220 sheet grid (cell 2.385 mm, r 3) a descent that bites
  2.0 mm into the wall stays named (the coarse-grid guard);
- the existing pin of a 12 mm disc over a 10 mm pocket (cell 0.25 mm)
  stays named.

**The cost.** On a grid of at most `r/8`, a rim sliver of uncut stock up
to the limit above (0.9 to 1.06 mm on a 0.75 mm grid with a 6 mm radius)
no longer keeps a conviction of this advisory law. The law never holds the
post (#3525 pattern), and such a sliver is a side cut at the grid's
resolution, not a plunge into stock. The collision and gouge laws do not
use this helper.

**Dropped.**

- A threshold bump on the stepdown: it weakens the law for real material.
- A per-sample read of the prior grid at the 73 footprint samples: the
  verdict then depends on where a ring sample falls in a rim cell, not on
  the geometry.
- A change in `Rest::surface_before`: it is exact per point and is not the
  cause; the operation's own rest correctly has no cut there.
- A message that names the wall: the descent does not cut the wall, so no
  finding is the correct answer.
- The corner test (above).

**To change later.** The helper is one function in
`crates/sim/src/verify/prior.rs`. A grid that records the part boundary
inside a cell could replace the pad with an exact read.
