## #5332 - Sync of main into side/path-kernel (2026-12-08): the fold key of the center-cut plunge and the Checks class of the kernel warnings

**What was decided.** In the merge of `main` (bbc7a0c67) into
`side/path-kernel` (748383c66):

- `fold_warnings_located` in `crates/ui/src/operations.rs`: both sides added
  a new warning kind with the fold key 231 (`main`: `CenterCutPlunge`,
  #5681; side: `PlanIncomplete`, #4715). The merge keeps the side's keys
  (231 `PlanIncomplete`, 232 `KernelExperimental`) and gives
  `CenterCutPlunge` the next free key, 233. The new test
  `center_cut_plunge_and_plan_incomplete_keep_their_own_groups` pins it.
- `class` in `crates/ui/src/egui_app/issues_card/check_class.rs` (new on
  `main`, #5504): its exhaustive match must place the side's two kinds. Both
  hold the post (`Warning::blocks_post`), and no collision law owns them,
  so both are `CheckClass::Unjudged`: no check may pass for their
  operation. `every_kind` gets one sample of each, so the existing pin
  `every_warning_that_stops_the_post_belongs_to_a_check` covers them.

The `starts()` conflict in `crates/pathkernel/src/order/stage.rs` is the
maintainer's decision on #5332 (side version kept); it is recorded in
`docs/decisions/4324-order-near-vertex-start.md`.

**Why.** One key for two kinds folds a center-cut plunge and a kernel gap
into one line with one first move: the second kind's own place and text
are lost (a hidden diagnostic). The side's keys are older on its branch and
its tests name them. For the Checks class, `Advisory` is wrong (both hold the
post, and the pin demands the split); `Collision` and `Fixture` would put
them under a row whose law did not find them. `Unjudged` is the stricter
reading: the operation's checks do not pass while the plan is incomplete
or experimental.

**Dropped.** Renumbering the side's kinds to give `main`'s key 231 to
`CenterCutPlunge` (moves two kinds instead of one). `Collision` for
`PlanIncomplete` (no collision was found). An ASK (neither is a change of
the same logic on both sides: each side added one new arm).

**Cost to change.** Low: one key number and one match arm.

### Second sync (2026-12-10): `main` 103e8ecb5 into the sync PR #6173

**What was decided.** `main` moved `fold_warnings_located` to
`crates/ui/src/warning_fold.rs`, the `Warning` enum to
`crates/sim/src/verify/warning.rs` and `warning_text.rs`, and the MCP
`finding` to `crates/app/src/mcp/job/finding.rs`, and it added
`StandInDive` (#5730, key 232) and `RapidNotJudged` (#6030, key 233). The
merge takes `main`'s files and adds the side's two kinds to each of them.
`main`'s keys stay (231 `CenterCutPlunge`, 232 `StandInDive`, 233
`RapidNotJudged`); the side's kinds take the next free keys, 234
`PlanIncomplete` and 235 `KernelExperimental`. This replaces the key
numbers of the first sync above; the test
`center_cut_plunge_and_plan_incomplete_keep_their_own_groups` still pins
the split. In `check_class.rs` the side's kinds stay `Unjudged`, next to
`main`'s `RapidNotJudged`. The status strip of `main` (#5955) no longer has
a status line, so the side's "Experimental" mark stands left of the batch
fix.

**Why.** Three of `main`'s kinds against two of the side's: moving the
side's two keys changes fewer kinds, and the keys are not persisted (the
fold is a display grouping).

**Dropped.** Keeping the side's 231/232 and renumbering `main`'s three
kinds.

**Cost to change.** Low: two key numbers.
