## #7450 - red main: the MCP probe set_wcs pin follows the measure-only run-on flow

**What was decided.** The test
`crates/app/tests/mcp/probe_set_wcs.rs` (#7132) no longer asserts an `M0`
in the measure-only program. It now asserts that the program has no `M0`
line and that it shows the reading on a `(DEBUG, PROBE ...)` line. The posts
are not changed.

**Why.** Train #7446 merged two riders that disagreed. #7106 removed the
closing `M0` of a measure-only Probe operation by design (in tolerance the
program runs on; out of tolerance it still stops with `M2`; the post option
`probeCheckStop` gives the old stop back), and pinned that in
`script_probe::probe_measure_flow`. The #7132 test was written against the
old flow, and its `M0` line was not what #7132 set out to pin (that test
pins the `set_wcs` field text, its default and range, and that `null` writes
no `G10 L20`). The smallest correct fix is the stale pin.

**Considered and dropped.**
- Restoring the `M0` in the posts: that undoes the reviewed #7106 change,
  which the owner's 770MX run asked for.
- Turning `probeCheckStop` on in the test: it would hide the default flow,
  which is the one users get.
