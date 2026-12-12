## #5698 - law (c) reads an arc at each point's own Z

**What was decided.** `reach_points` gives an arc its start and its chord joints, each at its own Z on the arc (`Move::segments3`: on an XY arc Z rides the sweep; an XZ or YZ arc gives its own chords). Before, every point of an arc was read at the END's Z. Law (c), its re-read against the program ahead (`prior::acquit_reach_by_prior`) and `reach_reference` take their points here, so all three follow. A level arc keeps the same points at the same height. `reach_cut` is unchanged: an arc keeps its whole-move clearing.

**Why.** A helix is an arc whose ends stand at different Zs. On a rising one the band's bottom was taken at the high end for the whole arc. A shank or holder that passed a wall near the low start, under the wall's top, was not named, while the same helix written as straight chords was. #4696 gave a straight move this reading; an arc kept the old one.

**What changes for a falling arc.** It was read at its end, its lowest point, along its whole length. That could only add a hit: an arc that passes a wall high and comes down only past it was named. It is read where it stands now, as the falling ramp of #4696 is, and is clean.

**Considered and dropped.**
- A visible refusal of an arc that is not level: every helical entry and every thread mill would be refused.
- The lower of the two readings at each point, its own Z and the end's: it keeps the false hit on the falling arc, and the straight move of #4696 does not read that way.
- A prefix of the arc's own cut for each point (`reach_cut`), as a straight move has. Probed, and not needed for this fault: the rib of `an_in_kerf_rib_hits_the_shank_in_both_directions`, met on a level arc of radius 1000 along the same line, is named on main as one arc, as its chords are.

**Not covered.** Between two chord joints an arc is read at the joints only, within the chord tolerance, as before.

**Cost to change later.** Five lines in `crates/sim/src/verify/reach_points.rs`. Three tests in `crates/sim/tests/reach_laws/straight_move_reach.rs` and one unit test pin it: a rising arc that passes the island low is named, as its chords are; a falling arc that passes it high is clean, as its chords are; a level arc reads as before.
