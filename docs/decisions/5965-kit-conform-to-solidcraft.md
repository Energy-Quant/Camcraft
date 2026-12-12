## #5965 - Conform to SolidCraft in all cases

**What was decided.** Owner decision of 6 Dec 2026, from the bodies of issues
#5959 to #5965 (see also #4245, the CAM-first workflow rule): "Conform to
SolidCraft in all cases. A gap in the kit goes to SolidCraft as a proposal.
No local look-alike copy stays." It builds on the #655 entries (the kit comes
from a pinned git revision).

**Why.** A local look-alike of a kit control drifts from the kit and doubles
the work. The kit is the one source of the look.

**Considered and dropped.** A local copy where the kit has a gap: dropped, the
gap is proposed to SolidCraft instead. A separate decision file for #655
file: dropped, the cut collects and deletes decision files, and the #655
entries already live in `RECOMMENDED.md`.

**Cost to change later.** Each local look-alike that exists today is removed
by its own issue; this entry only states the rule.
