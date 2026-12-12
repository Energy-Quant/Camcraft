## #5671 - The helix entry of 2D Adaptive holds the lap under the overload cap

**What was decided.** A 2D Adaptive operation with a helix entry gets a
pitch of at most `OVERLOAD_CAP x optimal_load x depth of the level`
(`machining2d/adaptive_helix_pitch.rs`). One law holds for each pitch that
the entry or a level change can use: the default law, a stated pitch and a
stated helix angle. A pitch above the cap is set to the cap, and a note on
the path says so. There is no minimum pitch: if the cap pitch needs more
turns than a helix can post (`MAX_HELIX_TURNS`), the pocket is refused by
name and the user picks a ramp or plunge entry or a deeper level. A pitch
that is already inside the cap does not change.

**Review fix (PR #5807, pre-check).** The first head kept a user pitch and
raised the cap to a minimum of 0.05 mm. A level 0.05 mm deep (cap 0.01 mm)
then got a lap 3.14 times the cap, and a stated 3 mm pitch left 16.0 mm3 for
each mm against a cap of 10.2. Both are closed by the one law above. Two
regressions pin them. The debug fixture is now a 50 x 34 mm pocket, so that
the pins run inside the test budget.

**Review fix 2 (PR #5807).** One pitch serves each helix of the pocket, so it follows the shallowest bite of the real ladder (`cut_levels_for`), not the stepdown. A short last level (floor -4.3 with a 2 mm step: 2, 2 and 0.3 mm) then holds its own cap too. Pin: `a_short_last_level_holds_its_own_cap`.

**Review fix 3 (PR #5807).** The catalog program `2d/adaptive-pocket` is built again for the shallowest-bite law (the helix pitch of its entry goes from 0.833 to 0.714 mm; the program was stale on the head of review fix 2). The sweep table below was measured on the program of the first law (0.833 mm); it was not run again for 0.714 mm. Each changed line of the program is a G03 arc of a helix (the entry and a level change), with the same X, Y, I, J and feed; only their count and Z change. A stated helix angle gets its own pin, `a_stated_helix_angle_above_the_cap_is_held_to_the_cap` (15 degrees: a 4.28 mm pitch; without the cap the lap takes 24.0 mm3 per mm against a cap of 10.2).

**Cause.** The helix leaves a ramp ring up to one pitch deep. The flat lap
after it removes that ring in one pass. The plan reads the bore as cut to
full depth, so it never sees the lap. On the pocket of the report (140 x 74
mm, tool 12.7 mm, `optimal_load` 0.10, depth 4.03 mm) the lap took 24.0 mm3
for each mm of path. The planner's own cap is 10.2 mm3 for each mm
(`OVERLOAD_CAP` 2.0 x 0.10 x 12.7 mm x 4.03 mm).

**Why this pitch.** The chip section of the lap is about the pitch times the
area that the cutter reaches, divided by the length of the lap. It grows in
a straight line with the pitch. The cap law sets the pitch so that the
section stays inside the cap that the planner allows for its own rings. The
default pitch of the entry law (one turn for each helix diameter) is not a
load law.

**Measured.** The pin `helix_entry_lap` (report pocket 140 x 74 mm before the review fix) reads the lap on a height map of
the entry (0.2 mm cells), the helix and the lap only. It fails on the
unchanged `main` at 24.0 mm3 for each mm and passes with the cap law, at
loads 0.10 and 0.1464.

**Catalog case.** The case `2d/adaptive-pocket` posts an Adaptive rough
with a helix entry, thus `adaptive-pocket.nc` and `adaptive-pocket.camproj`
are built again from `build.camscript` (`cargo xtask catalog --case
2d/adaptive-pocket`). A script of our own, not the law measures of the test,
swept the flat D6 cylinder along each move of the old and of the new program
(a sample at most each 0.05 mm) against the box model of the case.

| Check | Old | New |
|---|---|---|
| Moves of Adaptive rough | 13205 | 13213 (8 more helix arcs) |
| Wall or floor penetration beyond 0.0015 mm | none | none |
| Rapid into remaining stock | none | none |
| Largest axial depth that one feed move takes | 3.0 mm | 3.0 mm |
| Floor cells that a D6 tool can reach and that stay above Z6 | 0 | 0 |
| Cells where the new program leaves more or removes more stock | - | 0 and 0 |

**Limits.** The angle meter of `law_measure` does not change: it counts a
cell above the cut level at any height, so a lap over a thin ramp ring still
reads a wide contact. The law holds the volume of the lap, not the angle.
The average load of the spiral (the second part of the issue) is not part
of this change. 

**Considered and dropped.** To keep a stated pitch: it leaves the lap above the cap. To keep a minimum pitch: it raises the lap above the cap. To refuse the helix: a refusal of each helix
entry removes the feature. To plan the lap in the raster: the planner reads
the bore as cut, and a change there moves each adaptive path.
