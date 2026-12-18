## #4895 - Step a2: the seed of the entry stage and the check of a picked S

**Decided.**

- Step a2 is row a2 of section 7.2 of `docs/design/path-kernel-k0-rev3.md`:
  "entry (6): the seed and the pick check (3.3); the #3327 pick becomes
  allowed", law `seed_pick`. The shared stage is the entry stage (6). No
  other stage changes.
- The seed is a function of the entry stage, `entry::seed(region, choice)`.
  `EntryChoice` carries the pick (`with_pick`, `pick`); a pick with a
  coordinate that is not finite is refused (`BAD_PICK`).
- The check of a picked or a computed S, in this order:
  1. `SEED_KEEP_OUT`: the exact distance from S to the keep-out is below
     r0 + the tool radius (the helix with the tool on it comes nearer to the
     keep-out than the tool radius). A pick inside the keep-out is named
     here, not as `SEED_OUTSIDE`: the keep-out is the cause that the user
     can see.
  2. `SEED_OUTSIDE`: S is not inside the clearing region (the cutter-centre
     area of the level: the pocket less the tool radius and the leave, less
     the keep-out grown by the tool radius).
  3. `SEED_NO_ROOM`: the distance from S to the nearest wall of the
     clearing region is below r0.
  Each refusal names the nearest wall or keep-out point as its place, also
  `SEED_OUTSIDE` (review of #7464, BLOCKER 2). Each is a `SeedRefusal`: the
  named `Refusal`, the checked point (the pick), the smallest distance found,
  and how far the point must move at least (left out when it is not a
  finite number or when no move can fix it); `text()` gives
  the status-line text with the numbers (a `Refusal` holds only a static
  fix text).
- r0 is the helix radius of the choice, or half the tool radius when none is
  typed (the default of the helix entry of a1; design 3.2 "the helix
  diameter / 2").
- A pick that fails is refused. It is never moved. A pick with a
  coordinate that is not finite or not below 1e12 mm in size (the
  coordinate range of the region geometry) is refused when it is set
  (`BAD_PICK`), never clamped (review of #7464, BLOCKER 3).
- With no pick, S is the centre of the largest inscribed circle of the
  clearing region (decision `4895-controls-pick-the-seed.md`), and the
  status line names it as the computed entry with its tolerance. The search
  (review of #7464, BLOCKER 1) is a branch and bound over square cells of
  the box of the clearing region (the pole of inaccessibility of
  Garcia-Castellanos and Lombardo, 2007), on the signed room (the smaller
  of the signed wall distance and the signed keep-out gap less the tool
  radius; it changes by at most the length of a move, so a cell of half
  side h holds no room above the room at its centre plus h * sqrt 2). The
  box holds each piece, so no piece is missed.
  - Radius tolerance: 0.01 mm or 1e-6 of the span of the region, the
    larger one (`SEED_TOL`, `SEED_REL_TOL`). A cell is split while it can
    hold a room above the best by more than the tolerance, or can hold a
    fitting point while none is found.
  - Work limit: 200 million cell-edge evaluations (`MAX_SEED_WORK`), and at
    most 20 000 edges (`MAX_SEED_EDGES`). At the limit: with a fitting
    point found, S is given with the gap that the search proved
    (`Seed::tolerance`, named in the note); else `SEED_TOO_LARGE` ("pick the
    entry point"). A proof that no point fits gives `SEED_NO_ROOM`.
  - The computed S then passes the same check as a pick.
- No caller in this step: the boundary field (a3) and the recipes (a8, a9)
  take S. The helix of a1 keeps its place (tangent to the first cut). All
  kinds stay old; the default does not change; posting of kernel paths
  stays held.
- The app side of #3327 (the start point of 2D Adaptive, still open) does
  not change in this step: the old planner stays the default. The kernel
  takes and checks the pick now; the app passes the pick to the kernel at
  the recipe PR of 2D Adaptive (a8).
- HELIX_SLOPE (the review of #7437, SHOULD-FIX). The refusal is reachable:
  the sampling keeps each chord within half the angle tolerance, so the
  shared check fires only where the rounding of the numbers moves a sample.
  On a level 1e13 deep the depths are spaced 0.00195 apart and a chord of
  D6 at 3 degrees drops about 9 spacings; a chord of 10 spacings is 3.3
  degrees. The law `a_sampled_helix_move_steeper_than_the_typed_angle_is_refused_by_name`
  pins it. It is not dead code: it is the guard against the rounding of
  far coordinates, and it stays.

**Why.**

- Section 7 gives a2 as the step after a1, with its law name.
- Design 3.3 names the three refusals and "the fix text says how far the
  point must move": a number that a static fix text cannot hold.
- The keep-out first: the clearing region already leaves out the keep-out
  grown by the tool radius, so a pick near a fixture would else be named
  `SEED_OUTSIDE` or `SEED_NO_ROOM`, with no word of the fixture. The exact
  distance also catches a helix that the polygon of the grown keep-out lets
  through by its chord error (the case of BLOCKER 1 of the review of #7437).
- The branch and bound gives a proved bound: the first search (medial axis
  and grid starts with a compass search) missed a fitting point in a long
  slot and a far piece (review of #7464). The check of S is exact either
  way, so the search can only give a smaller room, never an unsafe S.
- On a long ridge of equal room (a slot), the bound splits cells along the
  whole ridge; the relative tolerance keeps that count near 3 million cells
  for each length of slot.

**Dropped.**

- One seed for each piece of the clearing region (design 2.4). The step
  gives one S for the whole region. A piece that S does not reach is a
  refusal of the boundary or the distance stage (`SPIRAL_NOT_STAR`,
  `FRONTS_NOT_REACHED`), never a silent gap. Open: the seeds of each piece
  come with the order stage (b2) or their own issue.
- Move a failed pick to the nearest point that passes: the design forbids it.
- Put the distance into `Refusal`: it changes the shared verdict type of
  each stage, outside the one stage of this step.
- Delete HELIX_SLOPE as dead code: an input reaches it.
- Clamp a far pick into range, or move a pick: never (Prime Directive).
- Keep the medial axis and grid starts: they give no global bound.
- Open (review of #7464, NIT): an exact diagonal contact at the keep-out
  limit can round 1 ulp below the limit and is refused; the check stays
  conservative and the text prints the rounded numbers.

**Cost to change later.** Low. Q9 (the final rule of the computed S)
replaces `computed` only; the check and the names stay.
