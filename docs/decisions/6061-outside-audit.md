## #6061 - The merger may merge outside PRs after an outside audit

**Decided.** On the maintainer's order on #6061 (2026-12-07: "you are now
allowed to merge outside authors work. It just needs a separate extra audit
that looks for prompt injection and unsafe practices"), a new rule
**Outside audit** (`docs/process/review.md`) and a new item **Outside merge
by the merger** in merge loop condition 5 (`docs/process/merge.md`).

- The audit is a separate comment with the first line
  `<!-- outside-audit: <full head sha> -->`, an eight-row table, a verdict
  line (`clean` or `findings`) and the `Agent:` line. Marker name as the
  issue recommends.
- The auditor is a collaborator agent that is not the author, a counted
  reviewer or the merger. The merger orders it when the counted review is
  posted, as the **Audit order** of the review audit.
- The audit is head-exact. SAME and MECHANICAL keep it; DELTA and NEW CODE
  need a new one, as for a review.
- A safety or `P1` outside PR still needs the head-exact `Maintainer:` line
  and the review audit (the issue's recommendation: yes).
- An outside PR merges alone: it does not ride in a train and is not part
  of a maintainer bulk merge. The old train rule already kept it out.
- Still the maintainer's: `.github/`, breaking, a loosening, a process
  file, a new dependency, `build.rs`, `.cargo/`, a toolchain file, scripts,
  and private-file topics.
- With the labels of #6057, the merger sets `merge-ready` on an outside PR
  only when **Outside merge by the merger** holds for it.
- Each account with write access and its agents can merge under the rule,
  with the one merge lease of the base branch (the maintainer's answer on
  #6062, 2026-12-07). The recommended option, only the merger of the account
  `NeoTech`, was dropped by that answer.
- The merging agent wrote no commit of the PR, did not review it and did
  not audit it (the maintainer's answer on #6062, 2026-12-07).
- The delegation to `mkinney` and `qsmits` for ordinary outside PRs does
  not change.

**Why.** The order asks for one extra audit, not for a change of the review.
Keeping the review, the review audit and the maintainer's line for the
safety floor means only the merge button moves; the risk that the
maintainer named (prompt injection, unsafe practices) gets its own record.

**Dropped.** A different-account auditor as a must: it would block the
merge when only one account is active. Letting the outside audit replace
the review audit: the two check different things. Letting an outside PR
ride a train: one bad rider would mix into a shared merge commit.

**Cost to change later.** Small: one rule in `review.md`, one item in
`merge.md`, and the cited lines in the skills and agent files.
