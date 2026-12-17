## #7106 - Tormach and LinuxCNC measure-only probe: no stop in tolerance, one tool change

**What was decided.** In `assets/posts/tormach.cps` and
`assets/posts/linuxcnc.cps`, a Probe operation that writes no work offset
(measure only) no longer ends with `(MSG, CHECK PROBE RESULT IN THE DEBUG
LINES)` and `M0`, and no longer forgets the loaded tool. Thus:

- A result in tolerance runs on. The values are on the `DEBUG` lines, which
  show in the operator's status display without a stop.
- A result out of tolerance still ends the program with its `(MSG, ..)` and
  `M2`, as before (Prime Directive).
- The next operation with the same probe writes no tool change (no
  `G53 G0 Z0`, `G30`, `T99 M6`). It still writes its `G43 H`, the Tormach
  `G53 G0 Z0` lift (#1596) and the LinuxCNC lift before its first X/Y move.
- A new boolean post option, `probeCheckStop` ("Stop after a measure-only
  probe (M0)", group Behavior, default off), gives the old flow back: the
  closing `MSG` and `M0` after each measure-only operation, after which the
  next operation loads the probe again (the operator can take it out at
  the stop).

The set-WCS path (G10 L20) is not changed.

**Why.** A real 770MX run (PathPilot v2.14.4, CamCraft 0.30.0) of 14
measure-only probe operations needed 14 Cycle Starts, and each operation
began with a full tool change to the probe that was already in the spindle.
The readings were correct; the flow was the problem. The out-of-tolerance
`M2` already stops the program when the operator must look, and the probe
tolerance is always a finite positive number: the generator and the sanity
check of the Probe operation refuse any other value at create and edit. So
the stop in tolerance added no safety. The issue asked for the old stop as
an option with "no stop" as the default.

**Considered and dropped.**
- Keeping the `(MSG, CHECK PROBE RESULT IN THE DEBUG LINES)` line without
  the `M0` by default: a MSG asks the operator to act, but no action is
  needed when the result is in tolerance. The DEBUG lines already show the
  values.
- Keeping the probe loaded but still writing the `M0`: the issue counts the
  stops as half of the problem, and with an `M0` the operator can remove
  the probe, so the next operation must change the tool again.
- Leaving out the `G53 G0 Z0` lift between two probe operations with the
  same probe: the lift is the #1596 guard (Z up before the first X/Y move
  of each section) and is not part of this issue.

**Cost to change later.** Low. The behaviour is one branch in each post,
behind one declared option. The default changes the posted text of each
measure-only probe program on these two posts; no committed golden holds a
measure-only probe program, so no golden moved. The pins are in
`crates/post/tests/script_probe/probe_measure_flow.rs` and
`crates/post/tests/script_dialects/tormach_stop_tool.rs`.
