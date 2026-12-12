## Process - bigger merge trains, and fewer merges that wait for the maintainer

**What was decided.** The maintainer ordered the change on 2026-12-08:
"we should categorize all PR's then for which can go onto each merge train..
and opent he ordinary one to 20.. the Safety and P1s to 8.. the Cant't ride
will have to become can ride somehow. and we need to remove my say so in
it.." His dialog answers set the scope.

- A train has at most 20 riders. A safety train has at most 8.
- Outside PRs (only after their outside audit), CI changes, rule changes and
  breaking changes can ride. The fix of a red main and a side-branch sub-PR
  do not ride.
- A breaking PR merges when it is reviewed, not only at a cut.
- A collaborator's safety PR, `P1` PR and `.github/` PR merge without the
  maintainer's word. A change that loosens a rule of the agents still needs
  it.
- An outside safety or `P1` PR merges on its audits (**Outside merge by the
  merger**). Outside CI, dependency, post script and rule changes stay with
  the maintainer.

**Stricter readings taken** (the order did not name the case):

- A `.github/` change that removes or weakens a check or a hold of a rule
  counts as a change that loosens a rule.
- A `.github/` change of a trigger, `permissions`, a secret use or a runner
  label keeps the maintainer's word, also from a collaborator.
- The red-main exception does not cover the two items above.
- The body of a train names each breaking rider with a `BREAKING CHANGE:`
  line, because `cargo xtask release-notes` does not read riders. The cut
  reads the riders by hand. Dropped: to keep breaking PRs out of trains,
  against the order.
- A collaborator's `.github/` change is built and reviewed locally, without
  `needs-maintainer`. Without this, the removed word has no effect. The
  reviewer runs no changed workflow or script by hand.
- "Post scripts" means `assets/posts/`. "CI" means `.github/`, not
  `scripts/`.
- An outside breaking PR, and an outside PR with `build.rs`, `.cargo/`, a
  toolchain file, a script or a private-files topic, stays with the
  maintainer.
- `mkinney` and `qsmits` do not get a hand merge without audits for outside
  safety or `P1` PRs.
- The **Review audit** grouping of a train (four riders for each batch)
  stays. A safety-floor PR that waits for no word gets its audit from a
  different account when one is active, as the rule already says.

**Dropped.** A higher cap for the one-by-one batch (it stays four). A train
for the fix of a red main.

**Cost to change later.** Process text only. No code enforces the caps or
the rider rules.
