## #4881 - Sync 5 refresh: main at 3205ef4a6 merged into the sync branch

Context: PR #7621 (sync #5, `sync/side-path-kernel-main-20261218`, head
8adffe2e97d56be1a91b623618925920b6619a56) was behind `main`. On the order of
the maintainer session, `origin/main` at
3205ef4a686f7154b28ba666d7e94e6c6b8bb8ca (270 commits past the side's last
merge base ed527cd4b) is merged into it with one merge commit. The older
decision file `4881-sync5-kernel-budget-modules.md` is not changed.

**1. No text conflict.** The merge was automatic; no file needed a hand edit.
Both sides changed three files, and each merged without a conflict:
- `crates/app/src/operation/generate.rs`: main's changes and the side's
  planner-switch arms (`run_job_arms(job, engine)`, `generate_on`, the kernel
  pocket branch) are in different hunks. Both are kept.
- `crates/app/src/operation/mod.rs`: additive lists (modules and re-exports).
- `crates/sim/src/verify/mod.rs`: additive module and re-export lines.
Decided: keep both sides, as git merged them. Why: no logic changed on both
sides at one place, and no safety check or refusal of either side is dropped.
Dropped: nothing.

**2. Tree check.** The merged tree differs from `origin/main` only in files
that the old sync head already differed in (the side's own files). It differs
from the old sync head only in files that main changed since the merge base.
Nothing of main is dropped.

**3. Small refresh, no full gate (by order).** The user ordered: "do the sync 5
refresh small, no full gate". So the quick gate and the batch gate were NOT run
on this head. The earlier full gate ran on 8adffe2e9 only. What was run, on the
final tree, one cargo command at a time:
- `cargo check --tests -p <pkg>` and `cargo clippy -p <pkg> --all-targets -- -D warnings`
  for camcraft-geometry, -pathkernel, -sim, -motion, -post, -app, -ui: all exit 0.
  Warnings that are not ours: `unused workspace dependency camcraft-i18n` and
  an unused import and `drop_in_place` lints in `vendor/flecs_ecs` (all on main).
- `cargo xtask boundary`: exit 0, no violation.
- Release safety floor: `camcraft-motion --test kernel_laws` 63 passed, 5 ignored;
  `camcraft-pathkernel --test laws` 250 passed; `camcraft-app --test
  pocket_pass_start` 21 passed, 7 ignored; `camcraft-app --test
  offset_pass_start` 28 passed, 18 ignored. 0 failed.
- Pin and crossing readings moved: none (no pin or crossing test failed).
Not covered: all other gate steps, the pixel lane, the other test binaries.

**4. Main state.** No "main is red" issue was open. The post-merge gate of
main at 3205ef4a6 is green (run 50350172286). The merge touched
`crates/motion/src/machining2d/mod.rs` as an automatic merge only: the side's
`kernel_*` modules and main's `kernel_budget` are both present.

**5. Final head.** It is named in the PR comment on #7621 (a file cannot name
the commit that holds it).
