## #6117 - a skipped post-merge run is not a green run

Decided unattended by issue-worker-6112 (effort:medium).

- **Chosen:** the **Post-merge hold** counts a run as green only when its `verdict` job is `success`. The walk
  passes over a `success` run whose `verdict` job is `skipped` or absent. `.github/scripts/post-merge-hold.sh`
  does the walk, and `xtask/tests/post_merge_hold.rs` pins it.
- **Why:** a docs-only push ends `success` in seconds with no test (#4054). The old walk stopped there and
  dropped the hold of the code runs below it.
- **Dropped:** a workflow mark. The conclusion of a run that has a successful job is `success`, and
  `run-name` is fixed before the job reads the diff. `paths-ignore` gives no run at all, and then "The head is
  listed" fails. A cancelled or failed skip run holds all merges.
- **Cost:** one `gh run view` call for each `success` run above the first green run.
- **Not changed:** the skip rule, the free-runner check, the listed-head check, the report job.
- **Cost to change later:** low. One script, one rule block, one test file.
