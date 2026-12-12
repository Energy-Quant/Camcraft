## #5603 - Pin the 2D Contour half of the quarter-turned work frame

**What was decided.** The 2D Contour half of #5603 is pinned by a test only,
with no code change. On `main` 7ab366b6f the Contour on the walls of seven
pockets (D10 flat, work frame turned -90, +90 and 180 degrees about Z, and
-90 with the G54 off the world origin) gives the same verify findings as no
turn, for each lead (none, arc, tangential, linear, perpendicular), with
planar links and with links kept down at depth. With the exact quarter turn
of #5651 taken out, the same pin fails: the perpendicular lead kept down
reads 1 crossing at +90 and at 180. So #5651 fixes the quarter-turn rounding
that this made-up part can show. The pin does not reproduce the issue's -90
findings: at -90 (the issue's quaternion, and with the G54 shifted) it reads
no Contour warning, with or without #5651.

The reporter's two Contour findings at -90 are not explained by this PR. They
stay with #5651 applied, and the note on #5603 names a different suspect: a
1 mm arc lead that the lead law shrinks to 0.125 at the seam edge that the
turned frame picks, which then crosses its own ring. That case goes to #6234.
The crossings of a ring Bore at turns that are not quarter turns (30, 45 and
-17.3 degrees on the note's made-up bore) go to #6233. With both open, this
PR closes #5603.

The Bore pin of #5651 and the new Contour pin move together into the
submodule `crates/app/tests/wcs_rotation_carry/quarter_turn.rs` of the
existing `wcs_rotation_carry` test binary. The top-level file stood at 471
lines; it is now at 396 (the 400-line law), and no new test binary is made.

**Why.** The reporter's part is private and cannot be used. A made-up part
after the issue's own steps (120 x 80 x 40 block, seven pockets 10 deep, the
issue's quaternion as typed) fails at +90 and 180 on the code before #5651,
so the pin has teeth for the quarter-turn rounding. It is not a reproduction
of the reporter's -90 Contour findings (#6234).

**Dropped.** A new top-level test file (testing.md: new tests join a
directory suite). Rim chains as the Contour source: a sharp-cornered pocket
rim is four open chains, so the pin picks the pocket floors, whose Contour
follows the walls.

**Cost to change later.** None: a test-only change.
