## #7176 - Rotary Guided stops each pass before a steep end face

**Decided.** A Rotary Guided pass that meets a steep step it never comes
back from stops at the last grid station before the step. "Steep" is the
jump guard's own test: the radius changes by more than the ball radius
between neighbouring stations. "Never comes back" means that every station
on the step's low side, to that end of the row, stays more than one ball
radius under the step's top. The step and everything on its low side are
left uncut. One note gives the count, the range of stop stations, and the
first six stops (pass, axial station, radius change). A pass also stops
before a station where the ball would cross the rotation axis, but only
when everything past that station, to that end of the row, is air or more
such stations, and the pass keeps a station before it. A second note says
where. A step the pass comes back from (a flight, a flute, a closed pocket)
stays in the row, and `guard_row` refuses it with its old text.
`guard_row`, `refuse_window_jump`, the contact guard and `prove_path` are
unchanged. They read every station that the pass keeps. The stop is
applied in `Field::row`, so the spacing search reads only the kept
stations as well.

**Why.** The issue offers two options. Option 2, axial limits, already
exists: the "Axial window" group on the Rotary Guided page
(`RotaryGuidedParams::window`). But the default area, the whole model,
still refused at any steep end. Option 1 is the one that makes the default
program generate, and the issue lists it first. "Comes back within a ball
radius" is what separates an end face from a flute crossing, and the issue
asks that a flute crossing keep its refusal text. The radial pose cannot
cut the step itself, so leaving it uncut and saying so is the Prime
Directive's "incomplete, named" state.

**Dropped.**
- Splitting the pass at the step and cutting both sides, with a Lift link
  between them. This is how an air gap is handled. It would cut the
  smaller diameter past a shoulder, but also scattered strips down an
  angled face. The issue says the end face is work for another operation.
  If a shoulder needs the far side, the axial window gives it today.
- Keeping the jump as a refusal with new text ("a steep end face" instead
  of "a flight or a flute"). The program would still not generate.
- Treating every axis crossing as air. A neck thinner than the ball inside
  the part would go uncut without a refusal. Only a crossing at a bare end
  of the row stops the pass.

**Known effect.** The side the pass keeps is the high side of the step.
On a part whose larger diameter is the short end (a flange on a long
shaft), the long shaft past the flange's face is left uncut and named in
the notes. Machine it with a second Rotary Guided operation whose axial
window covers it.

**Cost to change later.** Small. `rotary_guided_pass::stop_at_steps` is a
pure function of the row's radii with its own unit tests. To cut both
sides, return the gap instead of a range and let the walk split there.

### Addendum - the end face beside the ball

**Decided.** An angled end face does not only meet a pass as a radius
step. Where it crosses a pass at a slant, it can stand beside the ball:
the last station the pass keeps touches the face at or above the ball's
equator (90 degrees from the tool tip), and the contact guard refused
the whole program there. The face can also fall away inside the jump
law at the grid stations but past it between them, and the window guard
on the walked centres refused the whole program. Both are the same end
face, so both now stop the pass, named in a third note ("pass end(s)
stop beside an end face"):
- `stop_at_flanks` (in `Field::row`, after `stop_at_steps`): the last
  solid station kept, and the first, when it is on the flank, has a
  solid station kept before it, and has at least one station past it
  to that end of the row, all air or cut off. The pass stops at the
  station before it. Only these end stations are read, so the cost is
  a few contact reads per row.
- `walk_pass`: when the walk of the last run (or the first) is refused
  on the flank or by the window jump law in its end span, or in a span
  past which the run never comes back within a ball radius of the
  wall's own top (the #7176 end law), and a station lies past the run,
  the run ends one station earlier (or at that span) and is walked
  again. The wall's own top is the highest station of the failing span
  and of the stations within the touch band on its high side (before
  it for a fall, past it for a rise) - never a distant thicker feature
  of the run. Read against the run's whole top, a lobe past a taper
  (the taper's thick end 4 mm above the lobes) looked like an end face
  the pass never comes back from: with air past the part, a twisting
  guide's pass stopped there and planned, where the pass crosses a
  flute and must be refused
  (`ends::a_lobe_past_a_taper_with_air_past_the_part_is_refused_not_stopped_as_an_end`).

**Why.** An integration build reported the equator refusal at the
angled end right after the jump stop, and the oval and stadium
fixtures of `ends.rs` reproduce both refusals (a local sweep of 192 cases over oval and stadium bars, two balls, four guides: 13
refused with the grid-station flank stop alone, 0 with the walk stop too). The issue's "done means" is
that a bar with an angled end generates. The contact guard and the window jump law are
unchanged: they still read every station and every walked centre that
is kept, and every refusal away from an end stands.

**Dropped.**
- Stopping at a flank station with nothing past it in the row: that is
  the area's own end (an axial window's or the model's), and a wall
  past a window end is pinned as a refusal
  (`refusals::a_contact_past_the_window_end_inside_the_touch_band_is_refused`).
- Retreating on any walk refusal at an end (air inside a span, a
  blocked push-out): those name other faults and stay refused.
