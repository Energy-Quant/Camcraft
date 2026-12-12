## #5614 - The post engine refuses a tool above `tooling.max_tool_number` for every post

**What was decided.** The post engine judges each `TOOL n` of the stream
against the machine file's `tooling.max_tool_number` (#4087) once, right
after the stream is parsed and before the script loads
(`crates/post/src/post/tool_number.rs`, called from
`engine::run_program_with`). A higher number is refused by name
(`PostError::Refused`: "tool number 19 (END MILL) is above the machine tool
table maximum 18 (tooling.max_tool_number in the machine file) ..."), so
nothing is posted. The limit is inclusive: tool 18 posts on a limit of 18.
A machine that states no limit keeps today's behaviour. Every app path (the
program gate, one file per operation, mounts, MCP) and the `post` binary
reach this seam, so one check covers them all.

**Why.** Only the two Heidenhain scripts read `machine.toolNumberMax`; the
Haas post and every other post wrote `T24 M6` on a machine whose limit is
18 (the confirmed run on the issue). A check in the engine cannot be missed
by a script, and it runs before any hook writes a word, on the pattern of
the work offset limit (#4088, `work_offset::machine_refusal`).

**Considered and dropped.**
- A copy of the check in each `.cps` file: 29 copies, and a user's own post
  would still miss it.
- A finding in the app's machine check (`check_ops` / `check_tool_count`):
  it counts tools, not numbers, and does not run on the `post` binary or
  every MCP path. The engine refusal reaches the user through the same
  "post engine:" error on every surface.
- Removing the Heidenhain scripts' own check: it is now unreachable behind
  the engine refusal but harmless; left as is to keep the diff small.
- Stating `max_tool_number` in the shipped Haas and other machine files
  (the issue's point 2): the real tool table limit of each control is not
  in our public sources, and a wrong limit would refuse valid programs. Left
  for follow-up #5749, with a cited source per control. `number_of_tools`
  (changer slots) stays a distinct value and is not used as the limit.

**Cost to change later.** One function and one call. Moving the check to
another stage, or adding the app machine check as a second surface, does
not change the stream or the machine file grammar.
