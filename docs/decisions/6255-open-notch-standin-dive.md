## #6255 - Open-notch test expects the StandInDive warning on 2D Pocket

**Decided:** The test `a_short_open_notch_a_little_wider_than_the_tool_is_cut`
expects exactly one `Warning::StandInDive { at: 2, dives: 1 }` from 2D Pocket,
and no other warning. The 3D arm keeps "no warning". No production code
changes.

**Why:** The maintainer session decided this on the ASK in the issue thread.
The 2D path plunges at the open mouth, and about a third of the tool width
meets uncut notch stock. The warning from #6196 reports this dive correctly.

**Dropped:** Remove or narrow the warning. A real dive would then be silent
again (Prime Directive).

**Cost to change:** One test edit, if a later issue makes the 2D entry clear
of stock.
