## #4881 - Sync 5 of main into side/path-kernel: the kernel scratch budget next to the side's kernel modules

Context: the fifth sync PR of `main` into `side/path-kernel` (#4881), so
that the switch PR #5332 (side/path-kernel -> main) is mergeable again.
Main at 65040dc05f87c7d1c92e86f7a705a1296aa5edc7 (22 merges since sync 4's
62bf7701f, 391 files) is merged into the side at
1b3ef32101fd9e68e691a4813d8dfc4d401f7620 with one merge commit. Main was red
at that head (#7605: a Rotary Flow test of #7372 did not set the fields that
#7470 added). Its fix #7606 merged while this sync ran, so main at
ed527cd4b8f7ed3868841c87a79fbfbadfd58942 was merged in one more time (a clean
merge, one test file, 3 lines). No further head of main was merged.

**1. One text conflict: `crates/motion/src/machining2d/mod.rs`.** Both sides
only added lines at the same two places. The side added the modules
`kernel_level`, `kernel_held`, `kernel_pocket` and `kernel_rest` and their
re-exports. Main (#7042, #4444 s7a) added the module `kernel_budget` and the
re-export `BYTES_PER_VERTEX, SCRATCH, SCRATCH_BUDGET, ScratchBudget,
item_bytes as kernel_item_bytes`.
Decided: keep both sides, line for line. No name is exported twice, and the
merge compiles (`cargo check --tests` of each changed package).
Why: additive lists, no logic changed on either side.
Dropped: nothing.

**2. Files that both sides changed and that merged without a conflict.**
- `crates/app/src/commands/operation/generate.rs`: main (#7121) moved the
  cancel scope into a new `Staged::finish_cancellable` that also installs the
  verifier stop scope and refuses a job whose scan was cut short. It calls
  `self.finish()`. The side made `finish` call `finish_on(job_engine(..))`
  (the planner switch). Main's refusal therefore wraps both engines. The
  side's `GenerateOperation::new_on` (tests of the planner switch only) does
  not install a cancel or stop scope, as before.
- `crates/app/src/operation/generate.rs`, `crates/app/src/operation/mod.rs`,
  `crates/motion/tests/machining2d/main.rs`, `crates/sim/src/verify/mod.rs`:
  the two sides changed different lines (module lists and separate
  functions).

**3. No pin moved.** No side test needed a new reading. The kernel laws, the
pathkernel laws, the pass-start suites and the motion suites pass on the
merge with the counts of the PR body. There are no new `ignore` marks.

**4. A known failure of main, not of this merge.**
`files_r::f0_rotary_leave_review::a_pre_change_project_posts_the_same_nc_at_zero`
fails on the merge: the Flow case posts NC that differs from the pre-#7409
fixture at line 22. It fails in the same way on main at ed527cd4b (post-merge
run 50270745424, issue #7610, claimed for a fix by its owner). The side does
not change Rotary Flow. Decided: leave it to the fix of #7610 and take that
fix with the next sync. Dropped: a fix on this branch (it would duplicate the
work of #7610 and is not sync work); a third merge of main while this PR is
open (a sync does not chase main).
