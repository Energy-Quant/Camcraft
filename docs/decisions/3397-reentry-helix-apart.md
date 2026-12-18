## #3397 - A re-entry helix moves off an earlier helix's column at the same depth

**Decided.** When a pocket pass start in material is re-entered by the
user's helix (`entry_restart`, #2265), and that helix's orbit would overlap
the orbit of an earlier helix that bored to the same depth (centres closer
than the sum of the radii), the restart searches for another site with the
existing helix site search (each helix radius, the pass start and then
along the pass, eight centres), but skips each site that overlaps. The
first site that fits the certified room, crosses no prior cut and links to
the pass start is taken. Where no such site exists, the overlapping helix
is kept, as before. The same preference (apart first, else any clear site)
applies to the restart's other helix searches (the stand-in helix of the
air-entry and no-angle Ramp arms).

**Why.** The issue's "Done means" allows either choice: use the cleared
column, or move the site. Moving the site adds one rejection test to a
search that already proves each candidate: the room disc, the crossing of
prior cuts and the at-depth link. It adds no new kind of motion, so no new
safety proof is needed. On the band case (#3316 second read), Inside step 4,
the second helix moves from 0.50 mm to 3.38 mm off the first one (orbit
radius 1.5 each), and the band laws (no overcut, bounded leftover, the
engagement bound) stay green. The golden
`crates/motion/tests/golden/pocket_band_inside.cl` moves by that one
helix in each half of the band, and by nothing else.

**Dropped.**
- *Use the cleared column* (an axial dive into the earlier helix's column,
  then a link to the pass start at depth). A helix clears its full disc at
  its bottom depth only near its last point, so the column at depth is not
  cleared in general. A dive there would need a new full-disc proof
  (`plunge_law::disc_cleared`) and a new at-depth link with its own
  engagement bound. That is more new motion under the safety floor for
  the same result.
- *Refuse or fall back to a ramp or plunge when no apart site fits.* The
  overlapping helix bores mostly air in the earlier column, does not gouge
  and crosses no prior cut (`helix_is_clear`, `moves_clear`). A stand-in
  plunge into material would be worse for the user than an air turn.
- *Put the change into the path kernel's entry stage (K5).* The defect is
  in the old planner, which is the default planner. No rule in
  `docs/process/` stops a fix there (**Path kernel on main** limits shared
  kernel stages only). The kernel's entry stage can take the same law when
  it gets the restart.

**Cost to change later.** The overlap test is one function
(`machining2d::helix_apart::overlaps_prior_helix`), and the search has one
`apart` flag. Removing the preference brings back the old site order.

Provenance: our own plane geometry (two circles meet where their centres
stand closer than the sum of their radii). No vendor material consulted.
