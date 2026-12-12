## #5903 - The Z span of a set-up counts the length of each tool

**What was decided.** The span check of #5767 judges the Z span at the gauge
line, not at the tip: each path adds its Z positions as tip Z plus the length
of the tool that runs it. The length is the one the tool-size check already
uses, the whole protrusion from the spindle nose to the tip (flute + shank +
holder, after a modelled body, `tool_body::judged`). X and Y stay the tip's.
`Extent::add_path` now takes the tool name and its length, so neither caller
(the document check `check_ops` and the NC program check `machine_findings`)
can add a path without one. A tool length that is not a finite number above
zero is not guessed: when the machine states a Z stroke, the check refuses
`<set-up>: tool <name> states no length; the Z span cannot be judged`, and
judges no Z span for that set-up. A refusal of a Z span names the gauge
line: `... in Z (tip plus tool length), the slide is ... mm long`.

**Cause.** The Z slide carries the spindle. With one tool the gauge line is
the tip shifted by a constant, so the tip span was right. With two tool
lengths in one set-up the slide also travels their difference. The audit
probe on #5816: a 400 mm face and a second face in the same set-up, the same
cutter in a holder 35 -> 185 mm, gave no finding and the note "Z spans 7.000
of the 147.000 mm slide"; the slide needs about 157 mm.

**Measured.** Unit pins in `post::machine::span`: two flat paths with tools
of 50 and 250 mm span 205 mm in Z and are refused on a 147 mm slide; the same
paths with one length span 5 mm and fit; a length of 0, -10, NaN or infinity
is refused by tool name when Z has a stroke, and nothing is refused without a
Z stroke. App pin `two_tool_lengths_in_one_setup_past_the_z_slide_are_refused_and_never_post`
(the probe of the audit): the document check names the Z span, the
verification report holds it, and `post_setup` is an error. The pins that
existed keep passing: with one tool the span does not change.

**After the quick pass (two findings, each confirmed in the code).** One:
the NC program check read the stored tool record (`NcTool.tool`), while the
document check reads the installed tool. Since #5881 the installed tool of an
NC section is `NcTool.installed.judged` (`tool_body::judged` for a document
tool, `judged_body` for a library row). `machine_findings` now reads it for
the Z span, and for the tool table too, so the two numbers of one tool agree
in both checks. Pin `a_holder_body_past_the_z_slide_is_refused_by_the_nc_machine_check`
(`stock_sim_document`): a library row with a 185 mm holder body over a stored
35 mm holder spans 155 mm in Z on a 147 mm slide and is 237 mm long on a
150 mm tool table; the same row with no body gives no finding. Two: with an
unknown tool length `Extent::add_move` left Z out of the finite check too, so
a NaN or infinite Z passed on a machine that states no stroke. A tip Z that is
not a finite number is now recorded in each case. Pin
`a_z_that_is_not_a_number_is_refused_without_a_tool_length`. Dropped: a change
of the tool table only in a later PR. Then one section would report two
lengths for one tool, and the longer one would pass the tool table silently.

**Stamp.** No bump of `GENERATOR_OUTPUT_VERSION` or of the stamp salt. The
span check runs at post time over the cached moves (`check_ops`,
`machine_findings`); no generator emits a different move, and no cache
records a span verdict, so the law at `operation/stamp.rs` does not apply.

**Limits.** The lift is along +Z of the set-up frame: right for a vertical
spindle on a 3-axis mill, the same limit the #5767 span already states for
the axis mapping. A move with a tilted tool axis (`Move.axis`) or a tilted
set-up frame would move the gauge line along that axis; a tilt or rotary
machine that states a stroke needs that mapping first. Only the Picomax file
states a stroke today. A flipped Z WCS is refused at the verification gate
(`setup_wcs_flip`), and the physical gauge line is above the tip whatever
sign the program uses, so the flip does not change this law.

**Considered and dropped.** A separate `add_path_lifted` beside the old
`add_path`: a caller could still forget the length and judge the tip span
silently, so the one entry point takes the length. Judging only the
difference of tool lengths without the tip span: the slide must reach both,
so the extent over tip-plus-length is the exact quantity. Guessing a length
(for example the flute length alone) when one is missing: a short guess
passes a set-up that the slide cannot reach, so it is refused by name.

**Cost to change later.** The lift is one argument at two callers; a tool
axis per move can replace the constant +Z without changing the callers.
