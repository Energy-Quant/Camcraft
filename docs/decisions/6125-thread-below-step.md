## #6125 - Thread milling below a counterbore step

**Decided.** A stepped internal hole is no longer refused outright by the thread mill. At generate time, `machining2d::resolve_thread_steps` reads the narrow bore from the model. It takes the wall facets at the record's radius (within 0.03 mm) that run unbroken from the thread's floor upward. The thread then starts at the top of that bore (the step floor) instead of the hole's mouth. The kernel gets a plain, unstepped hole. Three cases are still refused by name:
- the thread reaches into the step: less than one pitch of narrow bore above the thread's floor;
- the step stands inside the thread's major circle plus `WALL_SAG`: some model facet, clipped to the span between the bore's top and the record's mouth, passes inside that circle, so the mill's teeth would cut it. A cone or a chamfer at the bore's mouth under a counterbore is refused this way;
- the narrow bore does not reach the thread's floor: the wider ring lies below the mouth, which is the ring the old refusal protected.

The kept-path re-judge (`kept_rejudge::thread_grant`) runs the same step resolution, so a re-judge reads the same thread span that generation read.

**Why.** Recognition already folds the counterbore into one record, so the step depth is lost. Re-reading it from the model needs no new saved field: no project-file change, and old files load unchanged. It is also cheap, since it runs once per stepped hole over the facets that generation already holds. The refusals keep every case the old blanket refusal guarded, where the mill could cut or miss something it cannot see.

**Dropped.**
- A new `Hole` field for the step Z, set by `merge_z`. This changes a saved record and every `Hole { .. }` literal, and gains nothing over the re-read.
- Threading from the mouth through the counterbore. This is wasted air, and with a step inside the major circle it would cut the step.

**Stamp.** No bump of `GENERATOR_OUTPUT_VERSION`. A project saved with the old refusal keeps its failure record ("counterbore fold") until the user regenerates the operation: the record is keyed by the unchanged stamp, and no wrong output can come of it. Every stepped internal hole was refused before this change, so no saved cache holds output that now changes. Every other hole generates byte-identically.

**Not in this PR.**
- The tap-drill gouge: a drill wider than a hole modelled at the minor diameter. That is a policy choice that went to the maintainer (#6125).
- An 82-degree countersink (half angle under 45 degrees) is not recognised as a hole at all: the cone facets fail the circle fit. A 90-degree countersink is a cap to recognition and threads clean (pinned). The 82-degree case is #6163.

**Cost to change.** The resolution is one module (`crates/motion/src/machining2d/thread_step.rs`) plus `thread_op::resolve_steps`, which writes the resolved entry into the operation's working params, with one call in generate and one in kept_rejudge. A later saved step field would replace `narrow_top` only.
