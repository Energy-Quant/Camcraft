## #7169 - Rotary Flow: the chord walk splits a chord whose pose turns too far

### The walk tests the pose turn of each chord (planner, not guard)

Chosen: `Walk::flatten` (`rotary_flow_pass.rs`) bisects a chord also
when the drift of the blend between its two station radials,
`axis_drift(radial(p0), radial(p1), r)`, is more than `tol / 2`
(`rotary_flow_frame::chord_turn_fits`). `prove_path` does not change.

Why: the swept-ball guard charges `r (1 - cos(turn / 2))` on top of the
ball radius for each move, and the walk's stations stand only `tol`
off the part. On a round bar the sagitta test also limits the turn,
because the curvature centre is the rotary line. On a flat face beside
the axis (the reporter's oval), the sagitta of a chord is about zero at
any length, but the radial turns by about the chord length divided by
the distance to the axis. One feed move turned 14-30 degrees, and the
guard refused the program correctly. Half the budget is the share that
`densify_sides` (#6076) already uses for its azimuth step.

Dropped:
- A guard that proves the true arc and pose blend and does not add the
  drift. The readings in the issue show that the sampled sweep of the
  refused move is equal to the chord read, so the guard bound is the
  sound one. (Correction: an earlier note here said the long chord was
  out of tolerance as output on a control without TCP. That is wrong
  for the shipped posts: Tormach, LinuxCNC and Haas split each
  A-turning move into inverse-time blocks within 0.005 mm. The real
  cost of a long tilting chord is stock left on the flats, about
  0.02-0.11 mm on the oval.)
- A larger stand-off of the stations. It moves every pass of every
  part off the surface to cover a turn that only some chords have.

### Which walkers get the test

The frame is not a field of `Walk`. The Rotary Flow walkers whose cut
pose is the station radial (the flow pass, the spiral, its seam
crossing and the spiral ramp) add one line, `let walk =
walk.framed(ax, basis);`. That gives a `Framed` walk, which borrows
the walk, and whose `flatten` has the same signature as
`Walk::flatten`. Thus their literals and their call lines do not
change. `Walk::flatten` keeps its signature and walks with no frame.
Both go through `Walk::flatten_framed`. `Walk` is as on `main`, and a
`Walk { ... }` literal or a `flatten` call that another PR adds or
changes still compiles and merges. A required field broke such a
literal (#7277), and an edit at the end of the literals or at the
call lines met the lines that #7277 changes.

Rotary Guided's walkers (`rotary_guided_pass.rs`,
`rotary_guided_link.rs`) still call `flatten`. Rotary Guided also poses
on the radial and can meet the same refusal on a flat face. It is left
as it is here, so that its digests (`rotary_guided/one_way.rs`) and the
`guided` catalog case stay the same. A change there is its own issue.

### A lean or lag pose turns more than the radial, but not inside a chord

Read on the round bar of the issue with lead 10 degrees and lag 5
degrees: move 3, the first feed move after the plunge, turns the pose
12.1 degrees on a 0.37 mm move. The plunge comes down under the
radial, and the first feed takes the lean pose. The guard refuses it.
`main` refuses the same move (checked with the turn test removed), so
this is not from this change. The later chords turn about 1.5 degrees,
close to the radial's own turn.

Thus a lean pose can turn more than the radial. The extra turn comes
from the joint between two moves: the travel direction changes, or the
pose changes from the radial to the lean. A split of the chord does not
make it smaller, because the first piece of the chord carries the whole
lean pose. A walk test on the emitted pose would only drive such a
chord to the depth cap. Thus the walk tests the radial, which is the
part of the turn that a split does make smaller. The guard still
proves each emitted lean pose and refuses by name. The refusal at the
first cut move with a lean is a separate defect of the lead-in.

### Why the round bar gets 45 more moves

On the round bar of the issue (1/8 in ball, r = 1.5875 mm), the walk's
own tolerance is 0.01 mm, so the turn cap is
`2 acos(1 - 0.01 / (2 r))` = 9.1 degrees. With the turn test only
logged, 89 chords pass the midpoint and the sweep tests but fail the
turn test. They are all spiral chords of 1.9-2.2 mm that turn
9.1-10.5 degrees, with a midpoint deviation of 0.0089-0.0093 mm, just
inside the tolerance. They are along the whole bar (0.2 to 34.2 mm on
the axis), not only near the ends. The ball centre stands 11.6-11.9 mm
from the axis there, thus the centre path is not a circle about the
axis, and the sagitta test does not cap the turn. 5,360 moves become
5,405 moves.

### Cost to change later

The test is one function and one wrapper of the walk. A walker that
gets a different pose law uses the bare `Walk`, or a frame of its own.
Only the flow pass has a pin of its wiring (a test that calls
`flow_pass`); the spiral, its seam crossing and the ramp use the same
line and are read by the round-bar readings of the PR.
