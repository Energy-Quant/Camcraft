## #7191 - The NC simulation judges fixtures by the mesh law of the post gate

**Decided.** `simulate_gcode` calls `fixture_struck::path_hits_at`, the law
that `verify` and the post gate use. The box laws stay the first check. A
closed mesh can only clear a box hit. The caller's tolerance stays the chord
tolerance of the arcs, as before.

**Fixture boxes that the caller states stay boxes.** With
`NcSimOptions::fixtures` set, no document mesh is read, also when a stated
box is equal to the box of a document fixture. The caller replaced the steel,
so the document cannot clear it.

**All boxes go in as turning steel with no axis.** The NC simulation refuses
each posed or rotary move, so the split between fixed and turning steel
changes no verdict.

**Dropped.** A second mesh rule in `nc_sim`: two rules can drift apart. A
note in the report for a fixture that its box judged: `verify` writes that
to the log only, and this path now does the same.

**Cost to change later.** Low: one call in `nc_sim/checks.rs`.
