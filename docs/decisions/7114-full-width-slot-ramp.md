## #7114 - A Ramp entry on a slot as wide as the tool walks the centreline

**Decided.** The centreline of a straight full-width slot is a certified
line for a Ramp entry. The ramp zig-zags on it at the entry's ramp angle (3
degrees when the entry sets none). A centreline that is too short for that
angle within the leg limit (64 legs, about 0.5 mm of line for a 1.27 mm
level) is refused by name. Before this change that slot dived axially and
gave a note.

**Why.** The refusal is the rule that a pocket has since #5612: a Ramp entry
that fits nowhere does not become a plunge into solid stock. One rule for the
two operations is easier to explain, and a visible refusal is safer than a
dive that the user did not select.

**Dropped.** To keep the dive for a very short slot: the operation would then
obey a different rule from each other Ramp entry. To give a Helix the same
line: an orbit needs an area, so a Helix on a full-width slot still dives and
says so (#5784).

**Cost to change later.** Low: one condition in `slots.rs` (`axis_ramp`).
