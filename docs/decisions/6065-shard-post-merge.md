## #6065 - Post-merge gate: the batch tier runs as 3 lanes

**Changed by #6114** (maintainer, 2026-12-07: "two"): the matrix now has 2
lanes. Where this entry says 3 lanes, it describes the first setup.

**Decided** (unattended, on the maintainer's order of 2026-12-07 on #6065):
`post-merge.yml` runs the batch tier as a matrix of 3 lanes on
`[self-hosted, camcraft-post-merge]`, `fail-fast: false`. Each lane runs
`cargo xtask gate batch --lane k/3` on the commit of the run and uploads
`gate-logs-post-merge-<run id>-lane-<k>`. A new `verdict` job runs
`cargo xtask gate-verdict` over the lane records and joins the lane outputs
with `.github/scripts/post-merge-lanes.sh`. The `report` job needs both and
reports green only when each lane and the verdict are green.

**Why this shape:**
- The lane split, `--lane k/N`, `--dry-run` with `--lane` and `gate-verdict`
  are already on `main` (#2908: `lane_split.rs`, `verdict.rs`). No new split
  is written: the existing round robin (queued steps, then the alone steps)
  is deterministic and reads no timing file. The brief asked for a new flag
  and a new split; the existing ones meet it, so this PR adds no xtask code.
  The new pin `the_post_merge_lanes_run_each_batch_step_exactly_one_time`
  reads N from the workflow matrix and checks that the lanes together run each
  batch step one time and that no lane is empty. A mutant that drops one step
  from the split turns it red.
- 3 lanes: 9 runners carry `camcraft-post-merge`; a run needs N + 2 runners
  (lanes, verdict, report), so 3 lanes let about two runs go at once. More
  lanes save less, because each lane builds the crates that it tests.
- The joined output keeps the shape that `post-merge-report.sh` reads (one
  summary header, FAIL / STALL rows), with the lane and its runner in front of
  each step. The report's red, stall, P1-suite and order rules are unchanged.
  The joined artifact keeps the old name `gate-logs-post-merge-<run>-<attempt>`.
- Same head: each lane records `git rev-parse HEAD`; lanes on different heads
  fail the join (possible only for a dispatch of a moving branch name).
- Lane artifacts have no attempt number and `overwrite: true`: a re-run of the
  failed jobs re-runs only the red lanes, and the verdict reads the newest
  result of each lane.

**Dropped:**
- Depending on PR #5343 (cut gate lanes): it is not merged. Its naming is
  kept where it fits (`--lane k/N` from `strategy.job-total`, a `verdict` job,
  one artifact per lane). Its runner list variable (`CUT_GATE_RUNNERS`) is not
  copied: all post-merge runners are alike, a fixed matrix is enough.
- A bash verdict: the tested `gate-verdict` is reused; the verdict job builds
  only xtask.
- `--lane` on `report`/a second workflow: one workflow keeps the run, its
  conclusion and its concurrency group as the merger reads them.

**Cost to change later:** N is the size of the `lane:` list in the matrix;
nothing else names it. Back to one job: `lane: [1]` (`--lane 1/1` is the whole
batch plan, pinned by `one_lane_of_one_is_the_whole_batch_plan`).
