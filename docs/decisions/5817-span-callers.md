## #5817 - The pattern copies and the simulation viewer judge the span of a slide

**What was decided.** The two callers that #5767 left out now judge the span
of a slide against a stated `stroke`:

- **Pattern copies at the post** (`posting_pattern::pattern_problems`). For
  each setup that posts at least one pattern copy, one extent holds every
  program operation of that setup and every copy of that setup. A span above
  the stroke blocks the post with the finding `setup <name> with its pattern
  copies: the program spans ...` (`the program with its pattern copies` for
  operations without a setup).
- **Simulation viewer** (`camcraft-sim check`, `check/limits.rs`). The moves
  of one set-up are judged together. Each span above a stroke is a
  `FAIL machine limits: line <n>: the program spans ...` line. A set-up that
  fits gets the note of the machine check.

**Why only setups with copies.** The program's own clause
(`machine::check_ops`) already judges each setup without copies. Without this
filter, the same refusal would be said twice for such a setup. A setup whose
program alone is too long is still refused two times (once by each clause,
with two labels). We accepted this: both lines are true, and the label tells
the operator that the copies are part of the second one.

**Which operations count.** The same set as `check_ops`: the operations of the
program, grouped by `op.setup`, on a machine kind whose slides `check_ops`
spans. Lathe, waterjet, laser, plasma and wire EDM machines are left out, as
in `check_ops`. A copy that cannot be built is already refused by name and
adds nothing to the extent.

**Simview grouping.** A section of the parsed program has a work offset
(`offset`, G54..G59) and its origin (`--wcs` or `G10 L2`). One set-up is one
offset at one origin, as the app's NC check groups by frame (origin, flip).
The NC words carry no flip, so the offset and the origin are the key. The
finding names the first NC line of the set-up, as the app's NC check does,
not "the program": a program with two offsets has two set-ups. An indexed
move is judged at its program words (`unturned`), as the travel check judges
it. A move that is skipped (its position is not known) is not in the extent.

**Considered and dropped.**
- One extent for the whole simview program: two offsets can stand on two
  presets, so their spans do not add.
- In the pattern extent, the copies of a member in place of the member's
  own path. When copy 1 is turned off, the member does not post at its own
  place, and the extent then reads a little too long. The program's own
  clause reads the member's path in the same case. A refusal that is too
  strict is safe; we kept the one rule of both clauses.
- The link rapids between copies (by tool) are not in the extent. They run
  at the clearance plane between the ends of the copies, inside the extent
  in X and Y.

**Limits.** The `stroke` data of the other 68 shipped machine files is not
added here. Each needs a public source for its machine, and none is stated
in the issue. The issue stays open for that work.
