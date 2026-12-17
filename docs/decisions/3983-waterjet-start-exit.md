## #3983 - Waterjet Profile start and exit picks

**Decided:** the Waterjet Profile takes a start pick and an exit pick (`PickCapability::Ring`). It uses the plasma's rules from #3334, through one shared assignment. `assign`, `run_on` and `length` moved from `plasma::picks` to `sheet::picks` with no change of behaviour. `assign` now takes the kerf, the control compensation flag and the voice of the cut. The waterjet seat reads the start pick before the corner start and the automatic seam. Under an edge start, the straight lead comes from the plate edge to the pick. An exit pick is the run on past the start, and it must stand at or past the overcut. A pick that a law cannot hold is refused by name and is never moved:

- a pick farther than 1.5 kerf widths from each closed profile;
- a pick when the cut has open runs only;
- a lead-in or a lead-out with no room at the pick;
- an exit pick inside the overcut;
- an exit pick under G41/G42, at the command door and in the generator;
- a pick on a contour that tabs hold;
- a pick on a hole that only the tight-hole rule can cut.

The Laser Profile rides the same generator but keeps `NotTaken(PICK_OWED)`. Its op passes no pick.

**Why:** #3334 gave the rule: "A waterjet kind that `main` adds later takes the same pick through the shared mechanism." The issue names `crates/motion/src/sheet/` as the place to share the assignment. One assignment, in each cut's voice, keeps the plasma's refusal words and the jet's words the same.

**Dropped:**

- *A tight hole with a picked start, led in from its centre* (the plasma small-hole pattern). The plasma's small-hole rule applies to every hole under a size. The jet's tight-hole rule is only a fallback when the leads find no room. A pick that asks for a lead-in where none fits is refused, so the pierce is never moved. Clearing the pick gives the centre pierce again.
- *Moving or splitting the tabs at a pick.* The issue says that a pick does not move or remove a tab. As for the plasma, a tabbed contour has no single start, so a pick on it is refused by name.
- *Giving the laser its picks in the same PR.* That is a different kind, and the issue does not ask for it.

**Cost to change later:** low. The laser slice is one arm in `pick_kinds.rs` and one argument in `laser_profile`. A centre-led tight hole under a pick would be one arm in `waterjet::seat::Seat::lay`.
