## #5791 - a refused cutter compensation fails readback rule `readable`

**Decided:** in `crates/gcode/src/readback/check.rs` (`unread`), the reader
error `GcodeError::CutterComp` (G41/G42 refusals, added on main after the
base of this PR) maps to `malformed(line)`. The `readable` row is FAIL, with
one finding on the refused line. The finding text is the reader error, which
names "cutter radius compensation". All other rules are not checked, and the
report blocks the post. Pinned by
`a_refused_cutter_compensation_fails_readable_on_its_line` in
`crates/gcode/tests/readback/report.rs`.

**Why:** a program that the reader refuses must never read back as passed
(Prime Directive: the output is correct or visibly refused). Some
`CutterComp` refusals are real defects: an offset segment too short for the
radius (a gouge), or an unset, negative or unknown radius. The stricter arm
needs no parse of the reason text. Taken by the maintainer session as the
recommended option under the standing order, during the refresh of this PR
onto main.

**Dropped:** `Report::not_checked(..)` for this variant. It is correct for a
scope refusal (compensation in G18/G19, in a canned cycle, an arc engage),
but it makes a real gouge refusal look like "not checked" and lets the
report pass. Also dropped: a split of the arm by the reason text, because it
ties the safety result to the wording of the message.

**Cost to change later:** small. A typed reason on `CutterComp` (scope or
defect) would let a later PR send scope refusals to not-checked; the pinning
test then needs a defect case in place of the G18 case.
