---
name: review-prs
description: Find the open, ready pull requests on NeoTech/Camcraft whose current head has no counted review, and dispatch the PR-reviewer agent on one PR at a time. Posts review comments and labels only; never approves or merges. Use for "review the PRs", "review PR #N", or `/loop 10m /review-prs`.
---

# Review open pull requests

Read first: `docs/process/review.md`, `docs/process/pull-requests.md` (AGENTS.md **Process layers**).

The `PR-reviewer` agent (`.claude/agents/PR-reviewer.md`) does the review of
one PR. This skill decides which PRs need it and dispatches it. Nothing here
approves, merges or pushes. Who merges: AGENTS.md "Merge law", and for an
outside pull request **Outside PRs are reviewed with `/review-prs`**
(`docs/process/review.md`) and **Outside merge by the merger**
(`docs/process/merge.md`). The agent of the review does not write the
**Outside audit** of that PR.

What makes a review count: **Review tier** and **Each record names its
agent** (`docs/process/review.md`). Before you dispatch, check what this
host can take (`self-assess-compute` skill): a review with a local build
needs `ONE-BUILD` or `FULL`.

## 0. One review at a time - the lock

With the `coor` queue, AGENTS.md "Review slots" replaces the one-review rule
of this section and of section 2: take a slot for the PR and head instead.
Without the queue, this section applies.

PR reviews never run concurrently (user, 2026-11-07: "make sure we are not
running concurrent PR reviews"): each one builds the whole workspace, and a
loop tick can fire while the previous review is still building. The lock is
the file `.claude/pr-review.lock` in the repo root (gitignored), one line:
`<PR number> <head sha> <UTC ISO time>`.

```bash
lock="$(git rev-parse --show-toplevel)/.claude/pr-review.lock"
if [ -f "$lock" ]; then cat "$lock"; find "$lock" -mmin +90; fi
```

- Lock present and younger than 90 min (the `find` prints nothing): a review
  is running. Say "a PR review is already running (#N since T)" in one line
  and stop - do not dispatch, do not queue.
- Lock older than 90 min: stale (a review that died). Check no
  `../cc-pr*-review` worktree is still building (`git worktree list`); if none,
  delete the lock, say "removed a stale PR-review lock (#N)", and go on.
  If a review worktree remains, remove it (`git worktree remove --force`,
  `git branch -D pr-<N>-review`) before going on.
- Also stop if a `PR-reviewer` agent you launched is still running in this
  session.

## 1. Find PRs that need a review

**Only PRs marked ready for review are reviewed - never a draft** (user,
2026-11-08: "Update the review-prs skill to only review PRs that is ready
to review"; AGENTS.md "Every PR opens as a draft"). A draft is still being
worked on and may take more pushes; reviewing it wastes a full build.

The one exception is a stale draft: a draft with no push for 24 h, no live
claim (no open claim comment and no `claimed` label), and no `../cc-pr*-review`
worktree for it. Such a draft gets a quick pass here, before a reviewer is
dispatched: if the quick pass is green, run `gh pr ready <M>` and let it
enter the normal review list; otherwise post one comment naming what is
missing. A draft that reaches a reviewer is still skipped by
`PR-reviewer.md`.

If the user named a PR (`/review-prs 58`), check it first:
`gh pr view <N> --json isDraft,state --jq '.isDraft, .state'`. If it is a
draft (or not open), say "PR #N is a draft - not reviewed until it is marked
ready (`gh pr ready N`)" in one line and stop. Otherwise take just that one
and go to step 2.

Otherwise list open PRs that are ready for review (non-draft) with their head SHA and counted reviews using `cargo xtask merge-plan --reviewed-heads`:

```bash
cargo xtask merge-plan --reviewed-heads --repo NeoTech/Camcraft
```

Each line prints `<number> <author> <headRefOid> <have>/<need> <agents_csv>`. Take PRs where `<have> < <need>`.

If the command prints an error or exits with a code that is not 0, this is
not "no PRs need review": stop and report the error. The scan reads linked
issue numbers from GraphQL `closingIssuesReferences`, the PR body, and
commit messages.

The scan tests "a counted review is on this exact head", not "a marker
exists" (**Only collaborators' reviews count**, `docs/process/review.md`).
A record is counted by the scan only when each of these is true:

- its first line is the marker with the full current head sha;
- it has an `Agent:` line, and its agent id is not the id of the PR body;
  or it has no `Agent:` line and its date is before `RULE_FROM`, the merge
  time of PR #5253. While that PR is not merged, `RULE_FROM` is `9999` and
  each such record counts. The scan does not print such a head.

`<need>` is the number of counted reviews that **Review tier** requires:
two by different agent ids for a `P1` PR, one for each other PR (a PR under
the safety floor included). The scan does not read the evidence rows of the
level (open each record and check the rows of its level), or the
diff-content trigger of **A safety PR is read from the diff**
(`PR-reviewer.md` step 1).

Each line that the scan prints is a ready PR, a fork PR or one of our own,
that needs a review. The exception is a head whose new commits since the
marker are only clean merges of main: `cargo xtask merge-plan --delta <N>
--reviewed <sha>` says SAME or MECHANICAL, and the review stands (no
dispatch; the label stays, and step 2b restores it if it is gone).

A `P1` PR that the scan prints with `1/2` needs its second review (the
exception of **One review for each head**). When in doubt, dispatch: the
reviewer decides with the full rule (`PR-reviewer.md` step 1).

Rule: **One review for each head** (`docs/process/review.md`). Read the PR
at GitHub before each dispatch. If a counted review, from this account or
from a different one, stands for the current head, do not dispatch, and
release a review slot that you took. For an exception of that rule, the
brief of the reviewer names the exception.

Nothing to review: say "no PRs need review" in one line and stop (this is the
common case on a loop tick - keep it quiet).

## 2. Dispatch exactly one PR

Read [the ownership guard](../issue-claims/references/ownership.md) before
dispatch. Check the issue writer and the PR-level review owner on GitHub.
Verify collaborator authority under the guard before recording a reviewer.
A contributor pre-check uses no reviewer record, marker or review labels.
Record the sole reviewer, exact head and base on the PR before dispatch.
Pass that record URL to the reviewer. A live owner means stand down and name
it. Keep the local `.claude/pr-review.lock` and its one-review rule as well;
it does not coordinate different checkouts or machines.

Take the oldest PR needing review - **one per invocation**; the next loop tick
takes the next. If the reviewer skipped that head in this session, take the
next line. Never launch two `PR-reviewer` agents at once.

1. Write the lock first:
   `echo "<N> <sha> $(date -u +%Y-%m-%dT%H:%MZ)" > "$(git rev-parse --show-toplevel)/.claude/pr-review.lock"`
2. Agent tool, `subagent_type: "PR-reviewer"`, run in the background, prompt:
   `Review PR #<N> of NeoTech/Camcraft. Ownership record URL: <record URL>.
   Base: <repository/ref/full SHA>. Starting exact head: <sha>.
   Your agent id: <agent id> (write "Agent: <agent id> · <account>" in the
   review). Review slot: <lease_id, or "none: local lock">.
   Evidence level: <normal | safety floor>. <The exception, if this head has
   a counted review.>
   Confirm the named identity and sole ownership before work. Re-read records
   and head before a verdict or labels. Append the ownership release with the
   result URL or skip/failure reason. Follow your definition: comment only,
   own worktree, clean up, remove .claude/pr-review.lock when done.`
3. On its completion notification, make sure the lock is gone (delete it if
   the agent failed to) and that `../cc-pr<N>-review` is removed. Do not poll
   while it runs.
   Verify the public release too. After confirmed dispatch failure, release
   the record with the failure reason; do not leave it active. An unknown
   worker state is not a confirmed failure.

The reviewer re-reads the public records and head before posting its verdict
or changing labels. If the head moved, stop without a current-head verdict.
On completion or failure, append a review-owner release with the result URL
or failure reason. Do not dispatch a replacement while the old owner is live.

**Build on the runner when one is online** (#1420; maintainer, 2026-11-13:
"then that is the decision, workflow_dispatch"). The agent, not this skill,
decides where the PR is built, because the decision needs the diff it reads
(PR-reviewer step 2b): with a self-hosted `camcraft-pr-test` runner online, no cut on it,
a PR written by a collaborator with push access ("Collaborators only"; the
workflow refuses any other author, which builds locally) and a PR that is
not "read, not built" and has no `.github/` change, it starts `pr-test.yml`
(`gh workflow run pr-test.yml -f pr=<N> -f sha=<head>`, `workflow_dispatch`
only), waits for the run and reads its per-binary result, and makes no
worktree or `target/`; otherwise it builds locally as before. A run that is
cancelled, times out or never starts is no verdict: the agent builds
locally or says "not built", never "pass". The review comment names where
it was built and links the run. This skill never starts the workflow
itself, and nothing here adds a trigger to it. The lock above holds either
way: one review at a time, whether its build runs here or on the runner.

## 2b. Labels - one colour per state, one owner per label

Rules: **Review labels** (the label table), **One owner for each label**,
**No label tug of war**, **The label follows the delta class** and **Merge
ready means all conditions** (`docs/process/pull-requests.md`, "Labels").
Read that table before you set or remove a label. `conflicts` is fixed with
a branch refresh (`git merge origin/main`).

**A review never removes `needs-maintainer` or `held-for-merge`**, also not
a clean review of a later head (AGENTS.md **The maintainer's word**, **A
maintainer answer is final**).

After posting the review, read `gh pr view <N> --json mergeable,labels`
(re-read once if it says `UNKNOWN`):
- clean review + `MERGEABLE` -> add `clean-head`. Do not add
  `merge-ready`: the merger sets it (AGENTS.md **Merge ready means all
  conditions**). Remove `needs-rework` if
  it is your own, or if your clean counted review is on a later head than
  its findings. Remove `conflicts` (you read `MERGEABLE` in this step);
- clean review + `CONFLICTING` -> add `conflicts`; do not add `clean-head`
  (never green while it conflicts);
- blocking review -> add `needs-rework`, remove `clean-head` and
  `merge-ready` in the same `gh pr edit` call; also add `conflicts` if it conflicts. A review with
  one or more `BLOCKER` findings is a blocking review, with the finding in
  an inline comment or in the body (section 2g);
- "Not built - needs a maintainer look" with no blockers -> add
  `needs-maintainer`, one time for each question; also add `conflicts` if it
  conflicts. With blockers it is `needs-rework` as above, and the comment
  still names the owner's decision. A "Not built" verdict is never a counted
  clean review: do not add `clean-head`.
- `needs-maintainer` is already on the PR -> leave it. If your review is
  clean, the comment says that the merge waits for the maintainer's line.
  The merger does not merge while the label is there (AGENTS.md **Merge
  loop conditions**, point 3).

A PR that changes `crates/ui/tests/snapshots/*.png` gets a blocking review
(`needs-rework`): **Pixel snapshots are release-lane**
(`docs/process/testing.md`). The fix is to drop the PNG changes and update
the structural assertions instead.

An orange verdict (`conflicts`) turns one of our own PRs back into a draft
(`gh pr ready <N> --undo`): the author refreshes it there, pushes, and
flags it ready again for a fresh review. A red verdict keeps the ready
flag. A fork PR is left as its contributor set it. Rules: **Every PR opens
as a draft** and the last item of "Labels" (`docs/process/pull-requests.md`);
for the first `needs-rework` comment, **An open change request wins**
(`docs/process/review.md`).

A conflicting PR of ours stays a draft until its refresh: **Refresh only at
merge time** (`docs/process/merge.md`), **Own blocked PRs first**
(`docs/process/issues.md`). The review skill does not flag ready; it only
reads the state.

Whoever refreshes a branch re-reads `mergeable` after the push: once it is
`MERGEABLE`, drop `conflicts`. Before an agent removes `clean-head` because
the head moved, it runs `cargo xtask merge-plan --delta <PR> --reviewed
<sha>` and acts by the class: **The label follows the delta class**
(`docs/process/pull-requests.md`), **A clean merge of main keeps its
review** (`docs/process/review.md`).
Merging a PR can turn others `CONFLICTING`, so each run also re-checks
every open PR labelled `clean-head` and adds `conflicts` to each one that
now conflicts. It removes `clean-head` there only if this account set it.

`clean-head` and `needs-rework` are never on the same PR: **An open change
request wins** (`docs/process/review.md`). The calls are `gh pr edit <N>
--add-label needs-rework --remove-label clean-head,merge-ready`, and the
reverse `--add-label clean-head --remove-label needs-rework`; then one
comment that says why. `conflicts` is not part of this rule: it stays an
add-alongside label.

A `clean-head` label with no counted review that still stands for the PR
(its current head, or an earlier head that `--delta` classes SAME or
MECHANICAL against it) permits no merge: the merger reads the review, not
the label (**Only collaborators' reviews count**, `docs/process/review.md`).
If this account set that label, remove it with the one-line
comment `clean-head removed: no review by a collaborator at <sha7>`. If a
different account set it, do not remove it: post that line as a fact one
time, without the removal, and that account decides.

## 2c. Token cost comment - when a PR turns clean-head

When a review ends with the PR labelled `clean-head` (step 2b), the
dispatcher (this skill's caller, not the reviewer - only the caller sees
the agent's usage) posts one more PR comment with the estimated token
cost of getting that PR to clean-head (user, 2026-11-10: "an average
token cost should be added as comment to each review based when its
merge ready").

- **What counts:** every agent run on this PR that the caller dispatched,
  plus the clean-head review itself - each review and re-review
  (`PR-reviewer`), conflict-resolution or replacement-branch agents, and
  the fix agent for our own issue PRs. Take each run's token total from
  its completion notification (`subagent_tokens`) and its model. The model
  is named for the cost only: it never decides if a review counts. The
  caller's own main-session turns aren't attributable per PR and are not
  counted - say so.
- **Rate:** usage reports one total, not an input/output split, so
  estimate it as 90 % input and 10 % output at list price - a blended
  upper estimate (cache reads, billed at about a tenth of input, make the
  real cost lower). Take the list price of the model of each run from the
  price table of its provider (for a Claude model: the model table of the
  `claude-api` skill). Example of the arithmetic only: a model at $5 for
  each million input tokens and $25 for each million output tokens has a
  blended rate of about $7. A run of a model with no list price (a
  self-hosted model) is listed with its tokens and the cost "not priced".
- **Comment shape** (one comment, first line is the marker so it's never
  posted twice for the same head):

  ```
  <!-- review-cost: <head sha> -->
  **Estimated agent cost to clean-head:** ~$X.XX (N tokens)
  | Run | Model (cost only) | Tokens | Est. cost |
  |---|---|---|---|
  | review | <model of the run> | 71k | ~$0.20 |
  | conflict fix (replacement #M) | <model of the run> | 64k | ~$0.36 |
  Blended upper estimate (90 % input / 10 % output at list price; cache
  reads make the real cost lower). Main-session coordination isn't
  counted.
  ```
- **Effort** (AGENTS.md "Every issue is weighted by effort"): under the
  total, add `Effort: <label of the issue the PR fixes>` and, if the issue
  escalated on the way, `(escalated from <label>)` - the data the effort
  table is recalibrated from.
- A run whose token total isn't known (e.g. a review from another
  session) is listed as "not known" and left out of the sum.
- No cost comment for `needs-rework`, `conflicts` or `needs-maintainer`
  verdicts; the next review that ends `clean-head` sums every run on
  the PR so far (earlier rounds included).

## 2d. Process PRs - version bump and announcement

A PR that changes a process file (`AGENTS.md`, `.claude/agents/`,
`.claude/skills/`, `xtask/`, `.cargo/config.toml`, `scripts/gate.ps1`,
`scripts/gate.sh`, `scripts/release.ps1`, `scripts/collect-decisions.ps1`,
`scripts/collect-decisions.sh`) says `Process change: yes` in its body and
does not edit `.claude/PROCESS_VERSION` (AGENTS.md **Process changes bump
`PROCESS_VERSION` and are announced**, #1153). The reviewer checks this; a
missing line or an edit of that file is a requested change
(`needs-rework`). The reviewer makes its own list of the loosened rules
from the diff; each item must be under `Loosened rules:` in the PR body
(`PR-reviewer.md` step 6). Exempt: the bump PR itself (`chore(process):
PROCESS_VERSION <n>`: MECHANICAL, read by the merger, no agent review,
merges at once) and #1488, which introduced the rule. The merger bumps the
number once per merge batch (`cargo xtask process-bump`)
and comments on the pinned issue #681 (Process changes):
`PROCESS_VERSION <n>` · PR #M · what changed · what a fork must do (usually
"pull the process files", the command in the issue body) · reload: each
running session reloads `AGENTS.md`, `docs/process/`, `.claude/agents/` and
`.claude/skills/`, and a fork runs `fork-sync`. That comment is
how fork maintainers subscribed to #681 hear about it.

## 2e. Targeted tests at review, no heavy lanes for each PR

Rules: **Heavy lanes at review** and **The light lane**
(`docs/process/testing.md`), **A review runs each test one time**
(`docs/process/review.md`), and for a train PR **Train check**
(`docs/process/merge.md`). The `PR-reviewer` agent does this in steps 2a, 4
and 5.

- The one targeted heavy step of a `P1` PR under the safety floor:
  `cargo xtask gate heavy --only "<crate> heavy: <target>"`. If it cannot
  run, "targeted heavy step not run" is a blocker, and the PR does not get
  `clean-head`.
- A `<!-- heavy-wave: <tree hash> -->` record (the `merge-ready` skill,
  step 4a) is optional. Its absence is not a finding.

## 2f. The evidence of the review (AGENTS.md **Review tier**)

Rules: **Review tier** (the evidence table of the two levels), **The class
follows the diff**, **A safety PR is read from the diff**, **Review audit**
and **Each record names its agent** (`docs/process/review.md`); **Safety
floor** (`docs/process/issues.md`).

- Say in the report if the PR is under the safety floor, and if it is a
  safety PR.
- The `PR-reviewer` agent writes the rows of its level in step 7. Check
  them against the table of **Review tier** when its report comes back. A
  review without a row of its level is a pre-check.
- The second review of a `P1` PR is a second dispatch with a different
  agent id, after the first review is posted. Its brief names the exception.
- A **Review audit** reads the review against that table and posts its own
  table.

## 2g. The form of the review - inline comments on the lines

Rule: **Outside PRs are reviewed with `/review-prs`**
(`docs/process/review.md`). A review is ONE GitHub review with the event
`COMMENT`: the findings are inline comments on the lines of the head, and
the overall body is short. The `PR-reviewer` agent has the full steps
(step 7). This is the form for each session that reviews, a second session
included.

- **The overall body** has the form of **Review form**
  (`docs/process/review.md`): the marker, the `Agent:`, `Slot:`, `Level:`
  and `Review:` lines, one table with the rows of the level, and one line
  for each finding. No long text: the details are inline.
- **One inline comment for each finding**, on its exact lines. It starts
  with `BLOCKER`, `SHOULD-FIX` or `NIT`. It says what is wrong, why (the
  rule, or the scenario with the input and the result) and the proposed
  fix. Where the fix is a small exact replacement, it has a GitHub
  suggestion block (a code block with the language `suggestion`).
- **Good things**: at most two inline comments that start with `checked:`,
  for something worth a human's attention.
- **The call**: `gh api repos/NeoTech/Camcraft/pulls/<N>/reviews -X POST
  --input <file.json>`. The JSON has `commit_id` (the full head sha),
  `event: "COMMENT"`, `body`, and `comments`: an array of `{path, line,
  side: "RIGHT", body}`, with `start_line` and `start_side` for a range.
  `line` is the line number in the file at the head, and it must be in a
  hunk of the PR diff (`gh pr diff <N>`, or the `patch` of the files API).
  GitHub posts the whole review or nothing.
- **A finding on a line outside the diff** goes into the overall body with
  its tag and `<path>:<line>`, or onto the nearest changed line, with a
  text that says so.
- **The count and the threads.** A `BLOCKER`, inline or in the body, is a
  blocker of the review, and that review is a change request (**An open
  change request wins**, `docs/process/review.md`): its body has the
  marker, the `Agent:` line and the line that names the blocker, and the
  inline comment has the evidence. For the labels, see section 2b. The
  rule of the threads is in **Outside PRs are reviewed with
  `/review-prs`**; the merger resolves the threads that are not of a
  `BLOCKER` in the `merge-ready` skill, step 4.
- The scan of section 1 reads the body of the review. The marker is never
  only in an inline comment.

## 3. Report

One short line per PR: number, author, verdict, link to the posted review,
and the count of its inline comments.
If a review could not be posted, say why. Do not merge or approve, and set no labels beyond step 2b's review labels; do not
close anything; do not reply on the contributor's behalf.

## 4. Mirror claim comments - add and withdraw

A claim comment is a claim (AGENTS.md "A claim comment is a claim"): only
collaborators can set labels, so anyone else claims by commenting a line
that starts `claimed:` or `/claim`. The label only mirrors the comment. On
every run, after the PR steps, sync the two both ways.

**Add.** Find claim comments by anyone but the owner account (the agents of
the owner account post as that account, and their claim line names the
agent):

```bash
since=$(date -u -d '-7 days' +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date -u -v-7d +%Y-%m-%dT%H:%M:%SZ)
gh api "repos/NeoTech/Camcraft/issues/comments?since=$since&per_page=100" --paginate \
  --jq '.[] | select((.body|test("(^|\n) *(claimed:|/claim)"; "i")) and (.user.login != "NeoTech"))
        | "\(.issue_url|split("/")|last) \(.user.login) \(.created_at)"'
```

For each line `<N> <login> <time>`:
- **ended** - after `<time>`, `<login>` withdrew the claim in a later
  comment (`unclaim`, `/unclaim`, "claim withdrawn", "releasing this
  claim", "the issue is free"), or a comment says the claim was "released
  by the maintainer" or "released (stale ...)": skip silently. An ended
  claim's old comment is never mirrored again, whatever the claimant
  comments afterwards - only a NEW `claimed:` / `/claim` line is a claim
  (without this the Withdraw pass and this one would flip the label every
  run);
- **paused issue** (labelled `P?` - AGENTS.md "`P?` is paused"): do not
  mirror; reply once (only if no later comment mentions `@<login>`)
  `This issue is paused by the maintainer (P?) - it isn't open for work yet; the claim isn't recorded. It will be once the maintainer sets a priority.`;
- **closed issue**, or **already mirrored** (`claimed` set and `<login>`
  assigned, or `claimed` set and a "Claim recorded for @<login>" reply
  exists): skip silently;
- **held by someone else** - an earlier claim by another contributor is
  still LIVE (not ended, and it passes the liveness test below), or one of
  the owner account's agents holds a fresh claim (4 h rule): do not
  mirror; reply once (only if no later comment mentions `@<login>`) naming
  the current claimant. A stale or ended earlier claim holds nothing: if
  the earlier one is stale and not yet released, release it NOW (remove
  that claimant's assignment and post the stale-release comment from the
  Withdraw pass - it ends that claim), then judge this claim on its own
  merits. The label and the assignee always follow the newest live claim,
  and the Withdraw pass judges the claim of the current assignee;
- **stale** (AGENTS.md "A claim must be live"): the claim is not live -
  no open PR by the claimant for the issue, no commit on the claimant's
  branch for it in the last 48 hours, and no comment by the claimant on
  the issue in the last 48 hours (a comment that withdraws or releases
  the claim is not activity: ended beats live). Do not mirror; skip
  silently. Check
  liveness with
  `gh pr list --state open --author "<login>" --search "<N> in:title,body" --json number,headRefName`
  (then confirm the PR really is for this issue: its body or branch names
  `<N>`), the dates of `<login>`'s comments on the issue, and, for a
  branch the claim names,
  `gh api "repos/<login>/Camcraft/commits?sha=<branch>&per_page=1" --jq '.[0].commit.committer.date'`
  (the branch lives in the claimant's fork, so the owner in the path is
  the claimant's login; if the call errors - no such fork or branch -
  count it as no recent commit);
- **otherwise**: `gh issue edit N --add-label claimed --add-assignee <login>`
  (if GitHub refuses the assignee, add the label alone) and reply
  `Claim recorded for @<login> - label and assignee set (only collaborators can set labels; your comment is the claim).`

**Withdraw.** For every open issue carrying `claimed`
(`gh issue list --state open --label claimed --limit 200`), look for the
claim behind it: a claim comment by a non-owner (or an agent's `claimed:`
comment, which follows the 4 h rule instead). If the only claim behind the
label was a contributor's comment that is now deleted, or that contributor
later withdrew it (`unclaim`, `/unclaim`, "claim withdrawn", "releasing
this claim", "the issue is free" in their last comment), remove the label
and their assignment
(`gh issue edit N --remove-label claimed --remove-assignee <login>`) and
comment `claim by @<login> withdrawn - issue is free again`.
If the claim is neither withdrawn nor released but is **stale** (none of:
an open PR for the issue, a commit on the claimant's branch in the last
48 hours, a comment by the claimant on the issue in the last 48 hours),
remove the label and assignment the same way and comment
`claim by @<login> released (stale: no open PR, branch commit or comment from the claimant for 48 h) - issue is free again; claim it again with a new comment if you are working on it`.
An issue that carries a "released by the maintainer" or "released
(stale ...)" comment after its claim comment is free: never mirror that
old claim again. Never change the labels of a `P?` issue in this pass,
stale claim or not - list it in the report for the maintainer instead.
A label with no findable claim of any kind and no "Claim recorded" reply
was set by a collaborator by hand: leave it.

Report one line per mirrored or withdrawn claim; nothing found stays silent.

## Periodic run

`/loop 10m /review-prs` re-runs this every 10 minutes for the session
(recurring loops auto-expire after 7 days; cancel with CronDelete). Each tick is
a cheap `gh pr list`; an agent is only spawned when a fork PR has an
unreviewed head.
