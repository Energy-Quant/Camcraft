## #6025 - The Tormach belt-range test expects the engine's tool-table refusal

**What was decided.** `the_belt_range_is_named_and_a_stray_tool_number_is_refused`
(`crates/app/tests/tormach_post.rs`) now expects `TOOL 1001` on the Tormach
770MX (machine file `tooling.max_tool_number` 1000) to be refused by the
post engine (`PostError::Refused`, "tool number 1001 ... renumber the tool
to 1-1000"), with no program, instead of a posted program that carries the
script's warning "outside PathPilot's tool table (1-1000)". It also pins
the inclusive edge: `TOOL 1000` posts with no warning. The refusal code of
#5737 is not changed.

**Why.** #5737 (#5614) made the engine refuse a tool above the machine's
limit for every post, before the script runs. That is the intended, safer
behaviour (Prime Directive: visibly refused, nothing posted), so the older
test called `engine::run(...).expect("runs")` and panicked on the new
`Err`, which turned the post-merge gate of `main` red (run 47758462819).
The refusal is correct for 1001 > 1000, so the defect was in the old
expectation, not in the new code.

**Dropped.** Weakening or skipping the engine check for Tormach machines
(would bring back a posted T word above the table); removing the stray-tool
case from the test (would lose the pin that the number is refused by name).
The Tormach script's own 1-1000 check stays as a second line for machine
files that state no limit.

**Cost to change later.** One assertion in one test.
