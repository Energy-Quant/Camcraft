## #6250 - Move the five-axis catalog regenerate and rebuild checks to the heavy lane

**Decided.** `catalog_multiaxis_five_axis::regenerates` and `::rebuilds`
(`crates/app/tests/example_catalog/case_multiaxis_five_axis.rs`) get the
heavy-lane `#[ignore = "heavy lane (#6250 multiaxis/five-axis): ..."]`, as
`2d/slots` (#2861), `multiaxis/wrapped` (#2869), `2d/adaptive-pocket` (#3163)
and `3d/rough-finish` (#3975) do. The 60 s budget of `run_case` is not
changed. `app heavy: example_catalog` (`cargo test --release ... --ignored`)
runs both checks with that budget at the cut. The debug test
`posts_three_clean_five_axis_operations` stays in quick and batch: it pins
the committed program, the three operation kinds and the tilted axis words.

**Why.** Measured first (the brief asked what the time is spent on):

- Debug, idle host: regenerate 13.2 s, rebuild 13.3 s. The issue's host
  needed 42-50 s for each, idle.
- The time is the three five-axis generators. Each operation alone through
  `camcraft-cli script`, debug: Swarf 3.0 s, 5-Axis Contour 2.5 s, 5-Axis
  Flow 6.1 s. Release: Swarf 0.84 s, Contour 0.56 s, Flow 1.30 s (about
  1 ms per move), plus about 1.3 s for verify, post and save.
- Generation is single-threaded and CPU-bound (user time equals wall
  time). A loaded host stretches it in proportion, so no debug budget near
  the idle time can be both load-proof and a guard.
- Release is about 3x faster than debug (4.0 s against 13.2 s on this
  host). In the heavy lane, the same 60 s budget still fails a regression of
  more than about 15x here, and a hang. The debug budget only caught one of
  about 1.2-1.4x on the slow host, and it failed at random under load.

**Dropped.**

- A budget relative to a measured host baseline: a short calibration does
  not follow load that changes during a 13-50 s case, so it is either loose
  or flaky. It also changes `run_case` for every catalog case.
- Fewer test threads beside these tests: the issue's host was at 70-85 % of
  the budget with the tests running alone, and the load came from other
  processes on the host, not from this binary.
- A smaller case (larger stepover, coarser tolerance): it changes the
  committed `.camproj` and `.nc` fixtures and their reviewed output. #3975
  dropped this for the same reason.
- Faster five-axis generators: a change of motion code under the safety
  floor, not a test-infrastructure fix. It is a separate issue if wanted.
- CPU time in place of wall time: `rebuild` runs a child process, and std
  has no portable thread or child CPU clock; it needs a new dependency.

**Cost to change later.** Low. Remove the two `#[ignore]` lines when the
five-axis generators get faster.
