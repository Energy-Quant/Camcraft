## #7190 - simulate_gcode takes the machine positions of G53, G28 and G30 as parameters

**Decided.** MCP `simulate_gcode` gets three optional parameters, in
machine millimetres: `work_origin_machine_mm` (the machine position of the
work offset zero, used by `G53` moves and frame changes), `g28_machine_mm`
and `g30_machine_mm`. They fill the parser's `ReferencePositions`. When a
program needs one that the caller did not give, the refusal keeps the
parser's line and code and names the missing parameter. With them, an
unmodified Tormach PathPilot program (`G53 G0 Z0`, `G30`, `T.. M6`) posted
from the same document simulates.

**Why.** A `G53 G0 Z0` goes to machine Z0. Its point in the work frame is
machine Z0 minus the machine Z of the work offset zero, and that value is
set at the control (probe, touch-off): neither the document nor the machine
file holds it. The `G30` spot is the operator's stored PathPilot preset
(`assets/posts/tormach.cps` says so too), also not in any file. A rapid at a
guessed height can hide a collision or report a false one, so the Prime
Directive allows only the true value or a refusal by name. The issue names
this route: "the tool should take it as a parameter and the error should
name that parameter".

**Dropped.**
- Read `G53 Z0` as "a retract to the machine's Z top" without a number:
  the simulator needs a work-frame Z for the next XY rapid; an assumed one
  is a guess.
- Take zero (`ReferencePositions::zero()`, as the CLI `check` does without
  `--wcs`): it places the retract at the work zero, inside the stock, and
  would report false rapid findings or hide true ones.
- Add a reference position to the machine file: the work offset zero is
  not a machine property, and the G30 preset is the operator's.

**Also decided: rapids before the first tool call.** With the positions
known, the same program then stopped at "the program moves before any tool
call": the post's first `G53 G0 Z0` and `G30` come before `T1 M6`. A
toolless section of rapids only is now not cut, and each of its lines is a
`rapid_not_judged` finding (no tool is loaded, so there is no cutter to
judge). A toolless section with a feed move still refuses the program.
Dropped: judging those rapids with the first tool (the tool is not in the
spindle yet), and dropping them without a finding (a silent skip).

**Also decided (review 6369659458): the machine travel of toolless rapids.**
The strokes do not depend on a tool. With a machine mounted, each toolless
rapid is judged against the machine travel (`MachineCheck::check_path`, as
for a tool section), so a toolless rapid that leaves a stroke is a
`machine` finding on its line (this is no proof of a G53/G30 value: see
the limit below). The `rapid_not_judged` message now names
what is not judged: stock, part and fixture contact. Dropped: keeping the
skip and only saying in the message that travel is not judged (the check
needs no tool, so a skip hides a finding that we can give).

**Also decided (review 6370189315): the work origin is the setup's offset
only.** `work_origin_machine_mm` fills the parser's slot of the setup's work
offset (`setup::wcs_slot`, `ReferencePositions::wcs_origins`), not the shared
default `g53_origin`. The shared default gave each offset G54..G59 the same
zero: a program that rapids in G55 and then changes to G54 moved by nothing
and gave a false clean report without a machine. Now each other offset
stays unknown, and a program that needs its zero is refused by name (the
parser's `MissingReferencePosition`). That refusal does not point at
`work_origin_machine_mm`: it names the unknown offset and says to state its
zero in the program (`G10 L2`) or to simulate under the setup that posts at
it. Dropped: running the frame check for each toolless section also without
a machine (it catches the offset change only after the parser has already
placed the cursor with a guessed zero); a fourth parameter for a table of
six offsets (no caller needs it yet; `G10 L2` in the program covers it).

**Limit (review 6370189315): the travel check is no proof of a G53/G30
value.** The machine travel check of toolless rapids judges the work-frame
point (its distance from the work zero) against the stroke, as for the tool
sections. A wrong `work_origin_machine_mm`, `g28_machine_mm` or
`g30_machine_mm` is not found by it; only a move that the stated values
place out of the stroke is. The code comment and the MCP tool text say so.
Dropped: checking the true machine position of G53/G30 moves against the
strokes in this PR (a change to the machine check of all sections).

**Cost to change.** Small. A later document field for the machine position
of a setup's work offset (for example from a probing cycle) can fill
`work_origin_machine_mm` by default; the parameters stay as overrides.
