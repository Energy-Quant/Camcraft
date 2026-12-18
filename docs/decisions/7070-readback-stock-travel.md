## #7070 - Give the read-back the setup stock and the machine travel

**Decided.** The read-back of a posted Klartext program gets, for each operation, the stock box of
its setup and the radius of its tool, and for the program the X, Y and Z travel of the machine
(`posting_readback/given.rs`). The stock box is the world box less the work origin of the setup
(`posting::wcs_context`): the same `work = world - origin` frame as the plan. The travel is the
machine file's `travel`, which the file states in program coordinates, so it is not moved. The units
are mm, as the read-back already assumes. When the operations of one program are on machines that
state a different travel, the program gets no travel, and the travel row says that the read-back is
not given it. The "defines stock" fact of #7029 now means that every operation has stock: one setup
without stock makes the stock row say "no stock is defined for the setup".

**Why.** Without these facts the stock rule and the travel rule never ran, so every Klartext program
read "partial", and a rapid through stock or a move past an axis limit in the posted text was not
found.

**Effect on `blocks_post`.** A program with a rapid into the stock off the plan, or a move past a
stated travel, now reads "failed" and `blocks_post` is true. Before, the same program read "partial"
with `blocks_post` false (unless another rule failed). A clean program now reads "passed" in place
of "partial"; `blocks_post` stays false.

**Dropped.** A flipped, rotated or turned setup frame: `qualify_source` still refuses those frames by
name ("read-back cannot reproduce the posted frame for ..."), so no sign or rotation is applied to
the stock. A tool radius of zero (the old value): the rule judges with the real tool body; an
unknown tool gives a radius that is not a number, so the rule says "the tool radius is not a length"
and does not judge. Travel per operation: `CheckInput` takes one travel for the program, and one file
holds one machine (`posting_mounts::single`).

**Cost to change.** Low. The facts are built in one module; the rules in `camcraft_gcode` did not change.
