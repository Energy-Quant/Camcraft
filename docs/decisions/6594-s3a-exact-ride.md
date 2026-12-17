## #6594 - a ride on exact edges passes the reduced-fidelity gate (S3a part 2)

**Decided.** A 2D Chamfer or a plain Trace on a model of reduced fidelity posts only when `operation::exact_ride::judge` proves each feed of the cached path on the exact line and circle edges of the model. Each other case keeps today's refusal, word for word.
- The loop: `operation::exact_loop` takes the points of the picked chains from the exact edges (chords within 0.00025 mm, arc fit 0.0005 mm). It is all or nothing for the operation. A model at full fidelity keeps its mesh loop, its moves and its stamp.
- The rule: it reads the moves, not the loop. A feed is a vertical plunge or lift over the edge, or a level move that stands on the edges at every point. `geometry::level_edge::prove` gives a bound over the whole move, not samples. No lead, link or ramp is excused.
- The moves must be the ones that the operation asks for. Each feed starts where the last move ended. No feed goes under the last level, and no rapid carries an arc. Each ride closes on its own start. At each level the rides cover every picked edge from end to end (`geometry::level_cover`, open places up to 0.01 mm). Thus an edge that two picked loops share, and that the union of the loops removes, is refused and not lost without a word.
- The budget is 0.010 mm for all shares together: the measured gap, the level error, the rounding of the posted words and the ride error. A straight move pays 3 half digits. Each half digit counts the two roundings: 0.0005 mm for the stream, and the half step of the program (none in mm when the work offset lies on whole micrometres, 0.00127 mm in inch).
- An arc is not judged by a share. `operation::exact_words` makes the arcs as the shipped posts write them: the centre from the written start, from the start of the stream, as a position, and moved by `arcCentreFit`. Two posts (TinyG and RichAuto) write an arc over half a turn as two blocks. They round the middle point, but they count the second centre from the point that is not rounded. That form is made too. The generator cuts a loop into arcs of at most half a turn, so it occurs only when the rounding takes an arc over half a turn (an edge just under 180 degrees). Each written arc must turn as the arc turns, and each of them is proved. A short arc that the rounding turns into nearly a whole circle is thus refused. An arc in inch can fail here, because an inch digit is 0.00254 mm.
- The arc forms are read from the 19 milling posts that `exact_words::JUDGED_POSTS` names, and from no other post. A shipped post that is not on this list is refused, so a new post opens nothing until a person reads how it writes its arcs. `exact_ride_arcs.rs` posts a circle through each post on the list and compares the written arcs with the true circle.
- The proof is about the picked models only. A stock that is a different model of reduced fidelity keeps its own refusal.
- The refusal of other post scripts, and the header line, apply only to the output that holds the ride.
- The gate asks the rule live. No verdict is stored. The second clause of the gate (the excess floor) still applies.
- The program header gets one line for each operation that passes in this way.

**The stricter option is taken where the plan did not decide:**
- A face table is trusted only when `ImportModel` or `UpdateModel` read it in this session. A table from a project file, a copy or an undo serves the readouts and opens nothing. The user imports the STEP file again after a load. Thus a wrong table in a project file cannot open the post.
- An edge without a measured gap opens nothing, also when its stated tolerance is small.
- A cone that starts past its tip (`minimum_cone_radius` over 0) stays refused: that ride is an offset of the edge, and the rule does not know the air side.
- Open runs stay refused: a ride must close. The width of a chamfer can be so small that its way through the air is inside the budget, so the distance alone does not tell. Open picks that the stitcher joins to one closed ring are a closed ride and pass (the outline of a plate is four lines).
- An edge with a coordinate, a centre or a radius over 100 m is refused: the rounding of the arithmetic is no longer small against the budget.
- The same facets in another order are refused when the cached features do not agree with the face table.
- Start and exit points, area controls, smoothing, pattern folders, a second setup, a turned, flipped or tilted work offset and a part in a spindle stay refused.
- A post script of the user's own, a shipped post that is not on the list (lathe, wire, sinker, plasma, laser) and R-word arcs are refused at the post by name: the rounding share does not cover them.
- A machine that is not a mill is refused: a turning post writes X as a diameter.
- A setup that turns the part is refused on a machine with a rotary axis. A post can turn the table there, and the rounding of the A, B and C words is not in the budget. On a mill without a rotary axis such a setup stays judged.
- An edge that the file names a circle, but whose spline does not lie on that circle, has no measured gap and is refused.

**Why.** The old refusal was correct: the ride was the edge of the mesh, and the mesh is off the true edge by its chord error. The exact edge with its measured gap is the first number that such a ride can be held to.

**The measured gap (changes the rule of `6594-edge-gap.md`).** `measured_edge_gaps` (`kernel/src/step_edge_measure.rs`) now gives a proved bound for the curve that a ride follows, and no longer a number near the tolerance of the file.
- The kernel accepts a part of an edge when its enclosure is under the distance that was asked for. The first question uses the tolerance of the edge, so the answer was near that tolerance. A line or circle edge is now asked again at 0.0001 mm. If that is refused, the span is halved, at most 6 times. The least proved bound counts. A refusal keeps the bound that is already proved.
- The import-wide floor is gone. It was the largest of the samples (20 for each edge) that the trims pass took on any face, 0.0089 mm on the interface plate. It set each line edge of the plate to 0.0089 mm, and the proved bound of those lines is under 1e-10 mm.
- The face table keeps a line between the two vertices, or a circle from the angle of the first vertex. The kernel's proof is about the edge's own curve. The distance between the two is now part of the gap.

On the interface plate (mm; minimum, median, maximum):

| Edges | Before | Now | Part of the vertices |
|---|---|---|---|
| 90 lines | 0.0089, 0.0089, 0.0089 | under 1e-9, under 1e-9, 0.0065 | 0.0065 at most; 44 lines are over 0.001 |
| 56 circles | 0.0089, 0.0095, 0.00999 | 0.00005, 0.0001, 0.0001 | under 1e-9 |

The rule now proves a 2D Chamfer and a Trace on each of the 30 level closed chains of the plate and on its outline (4 lines, at Z0 and at Z15). With the numbers before, it proved none: 0.0089 mm and the rounding of 0.0015 mm are over the budget. The whole ride is within 0.0023 mm for the Chamfer of a closed chain, 0.0019 mm for its Trace, and 0.0015 mm for the outline.

The other checks of the post still apply to each operation. The outline at Z15 posts as a Chamfer and as a Trace, and a rim of diameter 5.5 at Z15 posts as a Chamfer (`exact_ride_plate.rs`). A Chamfer of a rim at Z0 or Z5 is refused from above, because the cutter would go through the plate to get there. A Trace on a rim at Z15 is refused by the mark law, also on a model at full fidelity; this change does not touch that law.

The floor could go for this reason: it was never a measured value of the edge. It stood in for the one case that the kernel's bound does not see, a use without a trim, for which that bound is 0. Such an edge now gets no value at all, so the 0 can never be taken as a small gap, and each other edge keeps the bound that is proved for it. The measuring step of the plate takes 3.7 s in place of 2.1 s in an unoptimized build (import: 22 to 30 s).

**Outside this budget.** The budget is about the distance between the model and the program. These are true for each operation today, and this change does not judge them:
- A control that blends corners (`G64` with a tolerance, or the default of the control) can leave the programmed path by more than 0.010 mm at a corner.
- A shipped post that a person edits in the installed folder is read as the shipped post.
- A probe operation before the ride can write the work offset.

**Dropped.**
- A saved verdict, or a saved trust mark for the table: a project file could then open the post.
- A budget that does not count the rounding of the program: the words that the machine reads are then not the ones that were judged.
- A new text for the refusal that says why the exact ride failed (`judge` returns the reason): the wording is pinned by #6554, and the readout is slice S4.

**Cost to change.** Low. Remove the second condition in `op_problem` to get the old gate back.
