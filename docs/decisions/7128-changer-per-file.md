# docs/decisions - #7128: the changer capacity is judged per output file

## #7128 - machine limits judged per output file under One file per setup

**What was decided.** `machine_checks` (crates/app/src/posting_mounts.rs)
splits the program's mounts through `setup_change::split` before judging
the machine limits, so under "One file per setup" each output file is
judged as its own program - the same split the write path already uses.
The fix is one line plus the doc comment; every other Between setups
choice is unaffected because `split` is a no-op unless the choice is
FilePerSetup.

**Why.** The write path (`post_mounts_with` -> `split` -> `post_each`)
writes one file per setup, but the gate read the UNSPLIT mounts: one
mount carrying all setups' operations, so `check_tool_count` counted the
tools of every setup as one program. A 9 + 1 + 1 tool program on a
ten-pocket changer was refused even though no file would ever hold more
than 9 tools. One file per setup means each file is one program; the
limits must follow the file.

**What was considered and dropped.**
- Splitting in `machine_problems` instead: it would duplicate the split
  and leave the status line's machine vote (the other reader of
  `machine_checks`) judging the combined program.
- Threading a per-file flag down through `check_ops`: more surface for
  the same judgement; the split already expresses what a file is.
- Test machine "Tormach 770MX + microARC 4" (the mill-turn): its rotary
  pivot check refuses every setup that states no `wcs_from_pivot`, which
  is fixture noise unrelated to the bug. The plain "Tormach 770MX"
  states the same `number_of_tools: 10` and has no rotary axis.
- Stating each setup's `wcs_from_pivot` through the WCS commands: extra
  fixture state for a check the issue does not exercise.
- Probe operations (the issue's scenario wording): the gate counts the
  tool of any operation kind, and Done means asks only for three setups
  of 9 + 1 + 1 tools; probe ops would need pick fixtures. Face
  operations with eleven distinct flat end mills pin the same count. A
  ball-nose catalog tool was dropped because Face refuses ball-nose
  cutters at creation.
- Catalog tool speeds: the suggested speeds (up to 18000 rpm) run above
  the machine's stated 10000-rpm max, and the rpm refusals would drown
  the changer refusal. The test states its own speed (6000 rpm), as the
  rpm refusal tells the user to do. No builtin ten-pocket machine states
  a higher max speed.

**What it would cost to change later.** The split call is the one place
where "a file" is defined for the limit checks; if a future option ever
recombines setups into one file again, that call is the single point to
revisit. The pinning test also pins the combined-file refusal (eleven
tools on one file still refuse), so a loosening fails a test.