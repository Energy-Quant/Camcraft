## #7340 - Rotary Guided reads its jump law over the travel along the cylinder

**Decided.** The Rotary Guided jump law has one test,
`rotary_guided_stop::steep`. A step is steep when its radius change is
more than the ball radius and more than twice the pass's travel along
the cylinder. The travel is `hypot(dv, rho_mean * dphi)`: the axial
travel and the pass's turn about the axis at the mean radius of the two
centres (`rotary_guided_stop::travel`). The turn comes from the twist,
`Twist::phi`, at each axial station. The pass offset cancels in the
difference. All three readers use the shared test:

- `guard_row`: neighbouring grid stations;
- `refuse_window_jump`: walked centres within half a ball radius of
  axial travel, as before;
- `stop_at_steps`, the #7176 end stop.

The jump refusal, the steep-step note and the beside-an-end-face note
now name the whole law: a change of "more than the ... ball radius and
more than twice its travel along the part". Every other text is
unchanged, and so are the substrings the suites read ("jumps", "in
radius between neighbouring stations", "crosses a flight or drops
into a flute", "stop before a steep end face or wall", "stop beside an
end face").

**Why.** The law exists to catch a guide that does not follow the flutes
(#6461 decision 7). It is not a gouge guard. Gouge safety comes from the
push-out, the contact guard and `prove_path`, and none of them change
here. A twisting pass travels mostly around the part. On the reporter's
oval at a 100 mm lead, its radius changes 3.9 times its axial travel over
the flats. Along the cylinder the change is only 1.43 times the travel, a
57-degree climb. That is below the equator and below the law's own 63.4
degrees (a change of r within r/2). The axial law refused leads of 100
to 150 mm as "a flight or a flute". The exact section profile breaks the
axial law too, so a denser grid would not help.

**Unchanged by construction.**
- A straight guide: the turn is exactly 0, the travel is the axial
  travel, and the grid stations stand at most half a ball radius apart.
  The bound is then exactly the ball radius, as before.
- A round part: its radius does not change, so nothing is steep.
- `refuse_window_jump` still stops reading at half a ball radius of
  axial travel. Travel along the cylinder is never less than the axial
  travel, so the window still holds every pair it read before. Only the
  bound inside the window changes, and only for a pair that turns.

**Dropped.**
- Changing only `guard_row` and the window. In the prototype,
  `stop_at_steps` still read the axial law and stopped 150 pass ends
  mid-part as "steep end face". Most of the oval was left uncut. All
  three readers must use the same law.
- The centres' own azimuth as the turn. The centres stand on the pass's
  radial at `phi(v) + offset`, so the twist gives the same turn. The
  twist also gives exactly 0 for a straight guide, so the result stays
  byte-identical. An `atan2` read of each centre does not.
- Dropping the `max(r, ...)` floor (steep when the change is more than
  twice the travel alone). A step lower than the ball radius is never a
  flight, and a square end face or a shoulder would stop or refuse
  earlier. Mutation-pinned.

**A shoulder inside the part (pre-review).** The travel law can spread a
shoulder's rise over two grid pairs, each under twice its travel. Then
`stop_at_steps` no longer stops the pass before the shoulder. The walk
still meets the wall, either on the flank or through the window jump
law. `walk_pass` turned such a failure into a stop only at the row's
head or tail span with air past it, so a mid-part shoulder (a round bar
8 -> 12 or 12 -> 8 with a 4 mm ball, or a 70 to 85 degree cone, at
leads 30 to 400 mm) was refused where #7215 stopped it. We took fix (c):
a walk failure inside the row also stops the pass when the #7176 end law
holds over the whole row. Past the failing span (or before it, for a
rise), every solid station stays more than a ball radius under the top
on the other side. The pass stops at that span, and nothing on the low
side is cut, as `stop_at_steps` would have done. We dropped the other
two fixes:
- (a), reading the accumulated rise within the window in
  `stop_at_steps`: it only guesses at the wall from the grid. The walk
  measures it.
- (b), keeping the axial floor for a rise the pass never comes back
  from: on a short oval bar under a twisting guide, every climb over a
  flat is such a rise. In the prototype, (b) stopped the oval mid-part,
  which is the #7340 bug.

Fix (c) is never looser than #7215 for a step the pass does not come
back from. As first written it was looser for a failure the pass does
come back from: read against the row's distant top, a cam lobe past a
taper was stopped (see "The wall's own top" below). With the wall's own
top, a failure the pass comes back from (a flute, a flight, a cam lobe)
is refused. The note is the "beside an end face" one (a
flank stop), because the walk, not the grid, found the face. Its text
now names the whole law.

**A grid station beside a shoulder's wall (quick pass).** `family`
runs `guard_row` on every row before the walk, and `stop_at_flanks`
reads only the end stations of a row. On a square rise from 8 to 12
under a 30 mm lead, with the wall at 15.010 to 15.020 mm, the low-side
station at 13.000 stands just past 2 mm from the wall. It touches the
wall at the ball's equator, inside the row, so the guard refused the
whole program. #7215 stopped that pass at the wall.
`rotary_guided_stop::stop_at_shoulders`, applied in `Field::row_stops`
after `stop_at_flanks`, closes that gap. It looks for a wall that the
kept row never comes back from, using the #7176 end law over the kept
range. When a low-side station within the touch band of that wall is
on the flank, the pass keeps the high side only, up to the wall, as
`stop_at_steps` does at a steep step. A flank station away from such a
wall (in a flute, on the high side, or past the touch band) stays in
the row, and the guard refuses it. Only the stations within the touch
band of such a wall are read for contact.

**The wall's own top (safety-floor review).** Both shoulder stops,
the walk's mid-row stop and `stop_at_shoulders`, first read the end law
against the highest radius anywhere on the high side of the row. On a
taper, that top belongs to another feature. A tapered part (18 down to
10 mm) followed by a two-lobed cam under a 2 mm lead hit a lobe flank
in the walk. The pass climbs back out of that lobe, but the flank was
compared with the taper's distant 20 mm top, so it read as a shoulder.
Both passes stopped at station 10 with a false "beside an end face"
note. #7215 refused that program as a flute crossing. Each stop now
reads the end law against the wall's own top. In `stop_at_shoulders`
that is the higher of the two grid stations the split lies between. In
the walk it is the failing span and the stations within the touch band
on its high side (before it for a fall, past it for a rise). The walk's
end stops from #7215 (a run with air past it) read the same top. That
fix landed first on #7215 (`ends::a_lobe_past_a_taper_with_air_past_the_part_is_refused_not_stopped_as_an_end`,
falling and rising) and is merged here. A
stop needs local evidence that the failure belongs to a wall the pass
never comes back from; when that evidence is missing, the refusal
stands. The low side is still read over the whole rest of the row, so
it never comes back, as before. The margin is pinned: `- r` turned to
`+ r` in any of the four walk stops turns the tapered-cam pins red.

`stop_at_shoulders` also takes the first fall (or the last rise) that
has a flank station beside it, not the first wall in the row. Before,
it checked for a flank station only beside the one wall it found. On
two shoulders (8 to 12 at 15.010 to 15.020 mm, then 12 to 16 at 22,
under a 30 mm lead), the second wall was found and the first wall's
flank station at 13.000 was left to the guard, which refused the
program. #7215 stopped it. `leads::a_second_shoulder_past_the_first_leaves_every_pass_stopped_at_the_first`
pins it.

**One wall per end: the limit of `stop_at_shoulders`.** The read stops
each end of a pass at one wall: the first fall past which the kept row
never comes back, and the last rise before which it never came up. Each
must have a flank station on its low side within the touch band. A
wall with no flank station beside it is left to the walk (fix (c)). A
flank station beside a wall whose low side does come back, such as a
flute or a flight, stays in the row, and the guard refuses it.

**An undercut lip under a twisting guide is refused.** Take a 76-degree
lip: radius 8 to 15 mm, a wall leaning 1 mm back over the low side to
radius 12 at 14 mm, then 12. A straight guide and gentle leads (400 mm)
stop every pass at the lip, as #7215 does. Under a 30 to 150 mm lead, 8
of the reviewer's 30 lip cases are refused (the probe's lip family,
offsets 0, 0.3 and 0.6 mm, leads 0, 400, 150, 100 and 30).
The ball touching the lip's edge is pushed out to within a ball radius
of the lip's top (12.19 against 14.0 at the station past the lip). So
the row seems to come back there, and no stop holds. Neither grid pair
is steep under the travel law (13.74 to 12.19 to 10.01 mm). #7215's
axial law caught the second pair (2.19 mm over 1 mm).
The refusal comes from whichever guard meets the lip first:
- the jump law in the walk ("crosses a flight or drops into a flute");
- the chord depth cap;
- or the stepover law.

Those texts name the symptom, not the lip. We tried two fixes and
dropped both:
- Excluding the stations on the way down past a wall from the come-back
  test. It hid the tapered cam's flute refusal: a lobe's fall also
  continues past the failing span.
- Reading `stop_at_steps` with the axial law for an end. It stopped the
  #7340 oval mid-part again.

A refusal is safe: nothing is cut under the lip.
`leads::an_undercut_lip_under_a_twisting_guide_is_stopped_or_refused_never_cut_under`
pins it:
- under a straight guide and a 400 mm helix, a stop with no cut centre
  under the lip and no gouge;
- under the 30 and 150 mm leads, a stop of that kind or a refusal.

An undercut needs a tilted or side-cutting operation anyway: the radial
ball cannot reach under the lip.

**Known effect.** A fall along an end face that turns with the pass is
followed further than before. This is #7215's slanted stadium end under
a twisting helix. The walked centres fall about 3.2 mm within half a
ball radius of axial travel, but over more than 1.6 mm of travel along
the cylinder. The pass now rides that fall and stops at the steep step
past it, not beside the face. The test is
`ends::a_slanted_end_the_pass_rides_down_is_followed_while_its_fall_is_not_steep`.
It now runs under a 200 mm helix instead of 400, to move it off the
bound. The walk's window-jump stop beside the face is still reached,
and it is pinned by
`ends::a_slanted_end_whose_walk_falls_steeply_stops_the_pass_beside_it`
(a 22-degree end under a 150 mm helix, red when a window jump in the
walk is never an end).

**Cost to change later.** Small. The law is one function. A different
bound (another angle, or another travel measure) changes only `steep` or
`travel`. Their unit tests and the `leads` suite say what moves.
