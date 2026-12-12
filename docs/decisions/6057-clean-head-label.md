## #6057 - `clean-head` for a clean review, `merge-ready` for all merge conditions

**What was decided.** The maintainer ordered the change on 2026-12-07:
"make a process update for this, and relabel them".

- The new green label `clean-head` takes the old meaning of `merge-ready`:
  a counted clean review is on this head, and the PR is mergeable. The
  reviewer sets it. It follows the delta class (**The label follows the
  delta class**). `clean-head` and `needs-rework` are never on one PR
  (**An open change request wins**).
- `merge-ready` now means that the PR meets each merge loop condition now
  (**Merge ready means all conditions**, `docs/process/pull-requests.md`).
  Only the merger sets it. The merger removes it when a condition fails.
  An agent that removes `clean-head` removes `merge-ready` in the same step.
  A stop that holds all PRs (a red `main`, the post-merge hold,
  `HOLD merges`, `FREEZE`) does not remove it.
- The label replaces no condition. The merger still reads each condition
  at GitHub immediately before each merge.
- The `merge-ready` skill now collects the `clean-head` PRs as candidates.
  The skill name, the bold rule names and the `cargo xtask merge-plan`
  code stay the same. `merge-plan` has no default label: its
  `--label <name>` takes each name. Only the text that cites
  `--label merge-ready` changed to `--label clean-head`.

**Why.** On 2026-12-07, 43 open PRs had `merge-ready` and only 2 of them
could merge. The old name said "can merge" for "the review is clean".

**Considered and dropped.**
- Let the reviewer also set `merge-ready`: dropped, because a reviewer
  does not read the merge-time conditions (threads, audit, `Maintainer:`
  line, runners).
- A new code check in `xtask` for the label: dropped. The maintainer asked
  for a small change, and the merge loop conditions already decide each
  merge.
- Remove `merge-ready` on a red `main`: dropped, because a red `main`
  holds all PRs, and it would set and remove the label on each PR at each
  red run.

**Loosened rules.** None. The meaning of `clean-head` is the old meaning of
`merge-ready`, with the same setters and removers. `merge-ready` gets
stricter: fewer PRs carry it, and only the merger sets it.

**Relabel (after the merge).** The rule takes effect at the merge. Then the
merger relabels the open PRs one time: each open PR with `merge-ready` gets
`clean-head` (its counted review stays the evidence), and the merger keeps
`merge-ready` only on the PRs that meet each merge loop condition.

**Cost to change later.** Low: a rename of one label in the process files.
