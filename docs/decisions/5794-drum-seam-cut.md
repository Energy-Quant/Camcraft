## #5794 - Rotary Offset cuts its seam straight through a plain band of an unstructured mesh

**What was decided.** When no seam angle passes the turned-seam law (two
alike meridian columns, #54/#226/#228), Rotary Offset no longer refuses at
once. It looks for a meridian section where every facet the section crosses
is plain (on the outer skin, or standing at one station: an end cap), takes
the one in the middle of the widest plain band, and splits each crossed
facet on that half-plane (`multiaxis/rotary_seam_cut.rs`). The mesh's
surface does not move. The seam is then one straight column, as on a
revolve, and the wrap develops there. The sheet is judged by a new law
before anything is cut (`straight`): no facet left across the branch, no
edge open or on the wrong lap, every seam edge on the one column, the sheet
one period wide. Anything else keeps the old refusal, word for word.

The turned-seam law itself is unchanged, and the cut is tried only after it
fails at every angle, so every mesh that wrapped before develops exactly as
it did.

**Why.** A STEP cylinder with a pocket is meshed unstructured by the
importer: the invented fixture `testdata/models/drum_pocket.step` (the
issue's D50 x 80 drum) has 36,216 facets on 8,064 vertex azimuths, and 63
columns meet the default seam. No azimuth holds two alike columns, so the
drum was refused "at every angle the seam could take" though 280 degrees of
it are plain. Loosening the law (for example "straddlers on one radius")
would wrap a ragged seam, which PR #210's review measured as 12 to 1606 cut
tips inside the part. Making the seam straight keeps the law's reason and
removes its cause.

**Evidence.**
- Red before, green after (`crates/motion/tests/multiaxis/rotary_seam_cut.rs`):
  the STEP drum (about the fitted axis and about its own axis stated), a
  plain bar of twisted rings, and a twisted bar with a closed D-flat in 28
  placements. Each roughs with no cut tip inside the true section, the
  drum's pocket is cut to its r22 floor, and every tip under the skin stands
  in the pocket.
- Refusals kept: a feature all the way round and a shaft meshed with mixed
  column counts (`rotary_dflat.rs`, unchanged), and a groove all the way
  round a twisted bar (new).
- Mutations, run by hand and reverted: (A) every facet read as plain - the
  three refusal pins above go red (they wrap); (B) the cut pieces laid
  without their stated cover end - the `straight` law refuses all three wrap
  pins; (C) B with the law switched off - the drum and the twisted D-flat
  put cut tips inside the part. So the law and the lap statement are both
  load-bearing, and the tip check sees the gouge they prevent.

**Considered and dropped.**
- *Accept a ragged seam whose straddlers lie on one radius.* Dropped: it is
  still ragged in azimuth (the #210 gouge).
- *Two sections at psi +- eps instead of a stated lap.* Dropped: the strip
  between them is still a row of straddlers on two unlike columns. A stated
  lap per piece (`rotary_sheet::Lap`) is exact and leaves `lay` unchanged
  for every other facet.
- *Cut any section whose profile is single-valued in radius.* Probably
  sound, but nothing pins a curtain under a pocket floor or a flat. A seam
  through a feature stays refused.
- *Refuse every facet spread over half a turn.* Kept, with one exception
  that had to be made: the fitted axis stood 6 um off the drum's cap centre,
  so one cap facet held the axis inside it. That facet gets the axis point
  put in (three wedges of the cap fan) before the search; a facet that wide
  which is not a cap, or whose rim the axis meets, still refuses.
- *A weld-grain tolerance (1e-6) for "on the outer skin".* Dropped for a
  thousandth of the radius: about the fitted axis the drum's skin radii read
  12 um apart, so the fine tolerance barred every section. A facet wholly
  inside a shell that thin (25 um on the drum) holds no feature a tool
  enters. This is the one number here a reviewer may want tighter; the cost
  is that parts wrapped about a fitted axis refuse again.
- *Build the drum with the kernel's booleans.* Dropped: no path from a
  kernel-built solid to the importer's mesher exists. The fixture is a
  hand-made AP214 file, read through `camcraft_geometry::step` at the
  importer's 0.005 mm chord.

**Not covered.**
- Rotary Parallel refuses the issue's half-round slot too. It does not use
  the wrap sheet or its seam, so that refusal has another cause and needs
  its own reproduction.
- The issue's 8 wide slot wrapped half way round was not built as a fixture.
- A cap triangulated from rim vertices only develops as a degenerate
  segment. The importer's caps have interior vertices, so the drum does not
  meet this; a mesh that does is not made safe or unsafe by this change.
- The issue's script through the app and MCP was not run; the pins call the
  motion kernel on the importer's mesh.

**Cost to change later.** The cut is one module behind one call
(`rotary_seam_cut::sheet`); removing the fallback restores the refusal.
`rotary_sheet::lay_cut` and `rotary_seam::seam_edges` are the only shared
code it touched, and both keep the old entry points' results.
