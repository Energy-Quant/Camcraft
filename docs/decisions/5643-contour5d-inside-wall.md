## #5643 - 5-Axis Contour refuses a band that meets an inside wall open from above

**What was decided.** The ring ladder of the waterline rides the outer
(ccw) loops of the forbidden-centre region of each level and drops its cw
holes. A cw hole is either a buried wavefront (the cone's inner ring, the
8.58 mm gouge) or the wall of a hole, window or pocket open from above. The
5-Axis Contour now tells the two apart at each level: a cw hole with at
least one point whose ball column stands clear from the approach plane down
to the level (the entry column test of the rings, `support::column_clear`
at `r - tolerance`) is an inside wall, and the operation refuses by name:
"5-Axis Contour rides the outside of the model only: at Z .. its band meets
an inside wall (a hole or window open from above, at X .. Y ..) that it
would leave uncut - move the band out of the opening, or machine the inside
wall with a 2D Contour or 2D Pocket". A hole whose every sampled column
crosses the solid stays dropped without a word, as before. A hole smaller
than tolerance squared in area is a sliver of the union, not a wall.

The law lives in a new module, `crates/motion/src/finishing3d/ring_holes.rs`.
`emit_rings_seamed` gets one argument, `inside: Option<&str>` (the kind that
refuses, or `None`). `rings.rs` does not grow (578 lines before, 570 after:
its long comment on the cw holes moved to the new module). `waterline_outside_seamed` is the
waterline with that argument; `contour5d_seamed` calls it with
"5-Axis Contour".

**Why.** The triage of #5643 asks for the first, bounded fix: machine the
interior, or refuse the unsupported geometry by name; a new interior
algorithm is out of scope. Riding the cw hole as a ring is not enough to
machine it: the contour's pose law tilts the axis from the surface normal
(at most `max_tilt_deg` from it), so on a vertical inside wall the tool
lies at 50 degrees or more from the setup's Z, and in a window of 30 x 20
by 60 deep its shank meets the opposite wall. That is a new pose law, not
this fix. A plain `ok` with no cut inside the band breaks the Prime
Directive (a partial path that does not say what it left).

**Considered and dropped.**
- Riding the reachable cw holes. Dropped: see above; it would turn a
  silent omission into collisions.
- The same refusal for the 3-axis Waterline. Dropped from this fix: the
  issue is the 5-Axis Contour, the 3-axis Waterline's behaviour on holes
  is not reported, and a change there moves every waterline path with a
  hole. `None` keeps it byte for byte.
- A note on the path instead of a refusal. Dropped: the issue's own
  expectation and the triage call for a refusal by name, and a path that
  leaves the asked-for band uncut is not a finished operation.
- A second pass over the levels in `contour5d` before the ladder. Dropped:
  it computes every level region twice. The check runs on the region that
  the ladder already built.

**Cost to change later.** Small. A future interior pose law (an axis that
leans up the opening) replaces the refusal in `ring_holes::outer_loops`
with rings of the reachable holes for the kinds that can pose them.
The refusal text names the alternatives; it changes with them.

Not part of this decision: the operation still answers `ok` when its
outside rings carry fixture or shank warnings (the issue's second
point); the warnings stay on the operation and verify reports them.
