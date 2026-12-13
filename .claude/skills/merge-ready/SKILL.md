---
name: merge-ready
description: Merge the reviewed open PRs (label `clean-head`) as the merger of the base branch, and keep the `merge-ready` label true - collect, plan the order with `cargo xtask merge-plan`, merge through the `coor` merge queue. Use for "/merge-ready", "merge the ready PRs", a merge order, or the merge loop.
---

# merge-ready - merge the reviewed PRs, keep `merge-ready` true

Read first: `docs/process/merge.md`, `docs/process/review.md` (AGENTS.md **Process layers**).

Part of the repository (`.claude/skills/merge-ready/`), so every agent and
every fork runs the same procedure and gets the same order. It needs
`gh`, `git`, `cargo xtask merge-plan` (AGENTS.md "Refresh only at merge
time") and, where it runs, the `coor` merge queue. The rules are AGENTS.md
"Merge law". If this skill and `AGENTS.md` disagree, `AGENTS.md` is correct.

**Who runs what.** The merger is the agent that holds the merge lease of the
base branch (AGENTS.md **One merger for each base branch**, which includes
**Contributor mergers**). It runs all of this skill. Each other agent enters
its PRs in the queue (`coor queue merge enqueue`) and can run steps 0-2
read-only to see the plan. It never merges and never changes a label for
that. A worker never merges. Release cuts and tags stay with the maintainer.

**Who decides.** The merger decides each merge that AGENTS.md permits, and
asks no question for it (AGENTS.md **Autonomous always**). It merges a PR
when the six merge loop conditions are true (step 4). The maintainer decides
only the merges of step 3. An outside PR merges here only after a clean
**Outside audit** on its exact head (step 3). Never approve a PR (`gh pr review --approve`),
and never use `--admin`.

## Why the order matters

Every merge moves `main`. A PR that then conflicts must take a merge of
main: its head moves, its review no longer names its head, and it needs a
delta check - and the next merge can conflict it again. Merging ten PRs one
by one, in any order, can cost twenty refreshes. Three rules keep that near
zero:

1. **Batch, don't trickle.** Collect the whole set first, then merge it in
   the planned order, as a train (AGENTS.md **Merge trains**: one merge
   commit and one post-merge run for up to 20 PRs), in batches of at most
   four (AGENTS.md **Merge batches are small**), or in one bulk under AGENTS.md **Maintainer bulk merge**.
2. **A PR that merges cleanly needs nothing.** GitHub's merge commit of an
   unchanged, reviewed head is not a new head: no refresh, no delta. Merge
   the largest cleanly-merging set first (wave 1).
3. **Refresh late, once, one at a time.** A conflicting PR is refreshed only
   when it is the next one to merge, against the main of that moment, then
   merged before anything else is refreshed (wave 2). Never refresh a PR that
   is not next in the batch: the next merge to main throws that refresh away.

The planner is deterministic: the same base and the same PR heads give the
same plan on every machine, in the same order (ties end in the PR number).
The plan prints the base sha and each PR's head sha; two sessions comparing
plans compare those.

## 0. Preconditions - stop and say why if any fails

- **A cut holds nothing** (`docs/process/release.md` **No cut freeze**).
  Merge as usual while a cut runs. Two limits: the release PR (a head
  `release/v*`) does not merge and is not refreshed before its tag exists
  (`git ls-remote --tags origin refs/tags/vX.Y.0`; **The release PR**).
- **No red main.** Read the open issues yourself: `gh issue list --state
  open --search "main is red in:title"`. While one is open, only the fix of
  it merges to `main`. Rule: **Red main hold** (`docs/process/merge.md`),
  with the limits of the last item of merge loop condition 5. Each other
  PR waits.
- **No post-merge hold.** Before each merge to `main`, do the three checks
  of AGENTS.md **Post-merge hold** (no run holds, a free runner, the run
  of the head is listed) with the commands in "Batches" below. Read that
  rule; do not work from a copy here.
- **No `HOLD` or `FREEZE`** that you read on the channel is open, and the
  manual hold of the queue is clear (`coor queue merge list`, field `hold`).
- **Repo rules win.** Read AGENTS.md's merge rules (merge commits only,
  `--delete-branch` for our own branches, a `feat` merges when it is
  reviewed, a breaking PR too, stacked PRs, the draft rules)
  and follow them where they differ from this skill.
- **Never touch another session's checkout.** Run `git fetch` only; the
  planner needs no checkout. Merging happens through `gh pr merge`.
- Read [the ownership guard](../issue-claims/references/ownership.md) before
  dispatch of any refresh writer or delta reviewer. Check the public issue
  and PR records, not only the local review lock. A live owner means stand
  down and name it; do not push a worker's prepared branch yourself.

## 1. Collect

```bash
export COLLABS=$(gh api --paginate repos/NeoTech/Camcraft/collaborators --jq '.[] | select(.permissions.push) | .login' | tr '\n' ' ')
gh pr list --repo NeoTech/Camcraft --state open --label clean-head --limit 100 \
  --json number,title,author,isDraft,headRefName,headRefOid,baseRefName,headRepositoryOwner,mergeable,files,body,labels,reviews,comments
gh pr list --repo NeoTech/Camcraft --state open --label merge-ready --limit 100 --json number,labels
```

The candidates are the `clean-head` PRs (AGENTS.md **Merge ready means all
conditions**). The second list is for the label only: a `merge-ready` PR
without `clean-head` fails condition 2. Remove `merge-ready` there, with one
comment that names the condition and has your `Agent:` line.

For each PR re-read `mergeable` (`gh pr view N --json mergeable`; GitHub
answers `UNKNOWN` for a few seconds after main moves, so retry up to ~6 times
with a short wait).

For each PR, replace `N` below with its number and read all pages before
deciding whether to offer it. An empty review list does not prove that no
review exists: our reviewer agents normally post issue comments.

```bash
gh api --paginate repos/NeoTech/Camcraft/pulls/N/reviews
gh api --paginate repos/NeoTech/Camcraft/issues/N/comments
gh api --paginate repos/NeoTech/Camcraft/issues/N/events
```

**A contributor's review counts as a collaborator's** (AGENTS.md "Only
collaborators' reviews count", condition 1, the maintainer's order of
2026-12-10): the review or comment of each account counts. Check the review
or comment author against `$COLLABS` only for the label. Read the latest
`labeled` event for `clean-head` and check its actor too. A label from a
non-collaborator does not count. Report it and leave the PR out.
If an API read fails or the label actor is unknown, leave the PR out and
report the missing evidence. Do not infer approval from the label alone.

Require a clean, independent review with a `<!-- pr-reviewer: <sha> -->`
marker that names the reviewed head. Record its URL, author and head SHA.
A `<!-- review-cost: ... -->` marker alone proves neither a clean verdict
nor independence. Compare each marker's author with the PR author.
If only the author's markers and label exist, report
`#N: no counted review - not offered` and leave the PR out. This author-only
rule also applies when the PR author is a collaborator. A label set by
another collaborator cannot replace a missing review.

Agents can share a GitHub account. A review posted through the PR author's
account counts only with the evidence of **Each record names its agent**
(`docs/process/review.md`): the `Agent:` line with an agent id that differs
from the `Agent:` line of the PR body and, where `coor` runs, the check of
the review slot holder (`coor` skill, "Who held the review slot"). Record
the agent identity and the review owner record on the PR that establishes
this separation. A marker or an author's
unsupported claim of independence is insufficient. If that evidence is
absent, use the same refusal above. A review from a different collaborator
still must satisfy the independent-agent rule.

Worked examples (#1828; assume the other merge checks pass):

| Evidence for the current head | Result |
|---|---|
| Collaborator author; author-only markers and author-set label; no independent review evidence | no counted review - not offered |
| Another collaborator set the label; no counted review | no counted review - not offered |
| Collaborator author; same-account clean review with a named different agent and linked independent review dispatch/result | Keep the PR; record the review URL and head SHA |
| Clean independent collaborator review in an issue comment; no formal pull review; collaborator-set label | Keep the PR; record the review URL and head SHA |

The review must also show each evidence row of its level. Rule: **Review
tier** (`docs/process/review.md`). A review without a row of its level is
a pre-check: report `#N: no counted review - not offered`.

A `P1` PR needs two counted reviews by different agents on the same head at
the merge (condition 4 of step 4). Each of the two counts on its own rows.
With one counted review only, report `#N: waits for its second review` and
leave the PR out.

Rule: **An open change request wins** (`docs/process/review.md`) and
**Merge ready means all conditions** (`docs/process/pull-requests.md`):
`needs-rework` is never on a PR beside `clean-head` or `merge-ready`. The
call of the setter of `needs-rework` is `gh pr edit <N> --add-label
needs-rework --remove-label clean-head,merge-ready`; the reverse is
`--add-label clean-head --remove-label needs-rework`. `conflicts` is not
part of this rule.
Never offer a PR that has `needs-rework`. If a PR carries `needs-rework`
beside `clean-head` or `merge-ready`, or a `clean-head` label beside an open
collaborator change request on the current head, remove `clean-head` and
`merge-ready` (`gh pr edit <N> --remove-label clean-head,merge-ready`),
post the one comment with the `Agent:` line, and leave the PR out. Do not
set `needs-rework`: the reviewer who posted the blockers sets it.

Drop a PR from the list, with a one-line note to the user, when:
- it is a **draft** (a ready one is required for merging);
- it carries **`needs-rework`** (never offered; see the rule above);
- it carries **`needs-maintainer`** or **`held-for-merge`**: it waits for
  the maintainer or for the account that set the hold. Never remove one of
  these labels. Rule: merge loop condition 3 (`docs/process/merge.md`) and
  AGENTS.md **The maintainer's word**. After a removal by the account
  `NeoTech` without a `Maintainer:` line: do not merge, post one comment
  that asks the account `NeoTech` for the line, and do not set the label
  again;
- its **head moved since the collaborator's review** and the move is more than
  a clean merge of main. Use the head from the counted independent review
  recorded above, not a newer author-only marker, and classify the move:

  ```bash
  cargo xtask merge-plan --delta N --reviewed <reviewed sha>
  ```

  | Result | Means | Do |
  |---|---|---|
  | `SAME` | only merges of main, no hand edits (empty `--remerge-diff`): the tree is exactly what merging the reviewed head would give | the review stands and the label stays - keep the PR in the list, no agent |
  | `MECHANICAL` | hand edits only in rule-settled files (`.claude/PROCESS_VERSION`, `CHANGELOG.md`, `RECOMMENDED.md`, `Cargo.lock`, snapshot PNGs). For `Cargo.lock`: **A clean merge of main keeps its review** (`docs/process/review.md`) | the review stands and the label stays: read `git show --remerge-diff <merge>` yourself (a few lines); keep the PR if it follows the rule, no agent |
  | `DELTA` | a conflict was resolved by hand | leave it out: "PR #N needs a delta review of its merge" (read-only, the remerge-diff only, no new review of the remainder). Remove `clean-head` and `merge-ready`; the comment names the class and the first commit without a review |
  | `NEW CODE` | new commits, a merged branch that is not main, an octopus merge, or rewritten history | leave it out: "PR #N has new commits since its review". Remove `clean-head` and `merge-ready` with the same comment |

  Do not remove `clean-head` for a moved head before this classifier ran
  (AGENTS.md **The label follows the delta class**).

A PR that carries `conflicts` and reads `MERGEABLE` at GitHub now stays in
the list: remove `conflicts` in this step.

A PR that is **`CONFLICTING`** but otherwise review-clean is NOT dropped: it
goes to wave 2 (step 2). Add `conflicts` if it ends the run unmerged, and
remove `merge-ready` (condition 1 fails); remove `clean-head` only if this
account set it.

A PR that you drop in this step and that has `merge-ready` loses it: remove
the label with one comment that names the condition and has your `Agent:`
line (AGENTS.md **Merge ready means all conditions**).

If nothing is left, say "no reviewed PRs can merge" and stop.

## 2. Plan the order - simulate, don't guess

File overlap is a poor predictor (two PRs can touch one file without
conflicting, and `mod.rs` lists conflict all the time). Simulate text merges,
then check the merged wave before the first merge:

```bash
cargo xtask merge-plan --check <N> <N> ...
cargo xtask merge-plan --check --json <N> <N> ...
```

Pass only the explicit PR numbers retained in step 1. Do not use `--label`
here: it reloads the label list and includes excluded PRs again. The planner
does not validate review independence.

The `--check` step makes a temporary worktree from the simulated wave-1
commit. It runs `cargo check --tests` for the touched workspace packages,
one package at a time. Shared build inputs select all workspace packages.
It reuses the caller's `target/`: check builds only, no test binaries. It
removes its own worktree on success and failure. It never changes a real
branch or the caller's files. The default plan without `--check` checks text
conflicts only; it is not premerge validation.

Compiler diagnostics name their files and the PRs that change those files.
The tool removes these PRs and their stacked children, then plans and checks
the remaining wave again. An error without an identified owner excludes the
whole wave. `EXCLUDED` entries (JSON `excluded`) are not merge candidates.
The command returns exit 1 if it excluded a PR, even when the remaining
wave passes. Report the errors and leave those PRs out. Repeat `--check`
with only the retained PR numbers before the first merge. An operational
error returns exit 2 and gives no validated plan; stop and report it.

Record the base sha and each head sha from this plan. Immediately before
the first merge, read them again. If the base or any head moved, repeat
`--check` with the retained PR numbers. A check proves compilation only;
it does not replace the review or the required runtime tests.

The planner fetches each head and simulates merges with `git merge-tree`.
It prints the base sha, then:

- **Wave 1** - the largest set it found that merges cleanly one after the
  other, in order: stack parents before children (a child's base is the
  parent's branch, or its history contains the parent's commits),
  docs/process-only first, small before large, hot files (`lib.rs`, `mod.rs`,
  `state.rs`, `schema.rs`, `Cargo.*`, `AGENTS.md`) last. None of these needs
  a refresh or a delta review.
- **Wave 2** - every PR that conflicts with main now or with a wave-1 PR, with
  the conflicting files and a kind: `clean after wave 1`, `mechanical` (only
  rule-settled files) or `by hand`.

  A `plain refresh` entry is a PR git merges cleanly but GitHub reports as
  `CONFLICTING` (criss-cross history, e.g. a stack whose parent took a commit
  after the child branched). GitHub will not merge it as it is; its refresh is
  a merge of main with no hand edits, which `--delta` classes `SAME` - the
  review stands.
- A `WARNING` line means GitHub had not computed `mergeable` for some PRs; run
  the plan again before trusting wave 1.

Read the plan before you merge:

- When two PRs conflict **with each other**, only one can be in wave 1. The
  planner keeps the one that conflicts with fewer others. If the other matters
  more (a fix over a feat, a `P1`, the user's stated priority), run the plan
  again without the one to defer, and say so in the report.
- A stacked child whose base is not `main` is retargeted
  (`gh pr edit B --base main`) before its parent merges with
  `--delete-branch`; otherwise GitHub closes it. A sub-PR whose base is a
  side branch (`side/*`) keeps that base (AGENTS.md **Side branch**).
- Process PRs no longer touch `.claude/PROCESS_VERSION` (#1153), so they do
  not conflict with each other on it. A PR that still edits that file is
  sent back: the merger is its one writer (see "After all merges").

Show the plan in two lines in the report ("Wave 1 (no refresh needed): #A, #B,
#C. Wave 2 (one refresh each, in this order): #D - conflicts with #B in x.rs;
#E").

## 3. Ask only where the maintainer decides

Do not ask "yes or no" for a merge that AGENTS.md lets the merger decide.
A `fix`, `perf`, `refactor`, `feat`, docs, process or CI (`.github/`) PR of
a collaborator, breaking, safety and `P1` PRs included, with a counted clean review and each condition of step 4
true, merges without a question.

These merges are the maintainer's. Take each such PR out of the plan, and
merge the others without a wait:

| The PR | What the merger does |
|---|---|
| is a collaborator's safety PR (its diff has a hit in one of the two tests of condition 5 in step 4; run them yourself) or `P1` PR (**Review tier**, `docs/process/review.md`, says what a `P1` PR is) | merges without the maintainer's word, with the evidence, the audit and the reviews that merge loop condition 5 names for it. It stays in the plan |
| is a process PR with a `Loosened rules:` list, or that the review found to loosen a rule (a `.github/` change that weakens a check or a hold of a rule too) | merges only with the `Maintainer:` line for its head. Without the line: one ASK, no merge |
| has a `.github/` change of a trigger, `permissions`, a secret use or a runner label (`runs-on`), also of a collaborator or in a red-main fix | merges only with the `Maintainer:` line for its head. Without the line: one ASK, no merge. In doubt, it waits |
| is a collaborator's breaking PR (title with `!`, a `BREAKING CHANGE:` footer, a project-file version that older builds refuse) | merges as each other PR, alone or in a train. It does not wait for a cut |
| is an ordinary outside PR and not high risk (merge loop condition 5, first item, says which PR that is) | `mkinney` or `qsmits` merge it themselves; their agents do not decide or merge it. The merger merges it only under AGENTS.md **Outside merge by the merger**; then it stays in the plan. Without a clean **Outside audit** on its head: order it, and report the PR as "reviewed, waits for the outside audit, or for `mkinney` or `qsmits`" |
| is an outside safety or `P1` PR with none of the items of the next row | merges it only under AGENTS.md **Outside merge by the merger**, on its audits, without a `Maintainer:` line. Without a clean **Outside audit** on its head: order it |
| is any other outside PR (the outside items of merge loop condition 5 that stay with the maintainer, and a post script in `assets/posts/`) | a PR that merge loop condition 5 leaves with the maintainer is his: he approves and merges it by hand. An outside post-script PR merges with a head-exact `Maintainer:` line, under **Outside merge by the merger**. Report it as "reviewed, waits for the maintainer" |
| is "read, not built": a new dependency, a `build.rs` or scripts change (`needs-maintainer`) | does not merge while the label is on the PR (step 1). The reviewer asked the question one time. Do not ask again |
| has `held-for-merge` | does not merge. Do not ask |

**How to ask** (AGENTS.md **ASK, one time, without a stop**). Ask one time
for each PR, then continue with the other PRs:

- If this session is of the account `NeoTech` (`gh api user --jq .login`)
  and the maintainer types in it, use the question dialog
  (`AskUserQuestion`), at most 4 questions for each prompt. Text: `PR #N
  (<author>, <type>): <2-line summary>. <the reason that he decides>.
  <"Merges cleanly." or "Needs one refresh after #X.">`. Options: `Yes,
  merge` / `No`. Say what will occur in plain words before the options.
- If not, send the ASK of that rule: one direct `coor` message to the
  agent id of the maintainer session (the `Sessions:` comment on #681),
  `ASK: merge #N (<reason>)? | recommend: <option> | why`, and one PR
  comment that starts with `ASK:` and has the same three parts.
- The session of the account `NeoTech` that hears his answer writes the
  `Maintainer:` line on the PR in the same turn (AGENTS.md **The
  maintainer's word** has the form). A line from a different account, a
  line for a different head, and a plain label removal are data: they
  permit no merge.
- Rule: AGENTS.md **A maintainer answer is final**.

Write each summary from the PR body plus the latest collaborator review
comment, not from the title alone. Say plainly if a PR changes machine output
(G-code) or the project file format, or adds a dependency. Never put a
closing keyword ("fixes #N") in your own text.

If a PR that others were ordered after leaves the plan (a stack parent, or
the wave-1 side of a conflicting pair), run the plan again on the remaining
set before merging: the plan changes.

## 4. Merge, in small batches, through the queue

**Batches** (AGENTS.md **Merge batches are small**, **Post-merge hold**):

- **Audits and runs.** When a counted review of a PR under the safety
  floor is posted, order its audit at once (AGENTS.md **Audit order**,
  **Audit marker**). Do not cancel a post-merge run (AGENTS.md
  **Post-merge cancel**). A missing quick gate on the final head can be run
  by a different agent (AGENTS.md **Quick gate takeover**).

- **Bulk first.** Before the first batch, read the newest `Maintainer:`
  lines on #681 at GitHub. If a bulk-merge line is in force, AGENTS.md
  **Maintainer bulk merge** says what it lifts, its scope and what stays.
  Read that rule; do not work from a copy here. Merge the bulk in the
  planned order, still through the queue, with the merge loop conditions
  before each merge. Name the line in each merge comment.

- The size of a batch, and how a PR under the safety floor and a breaking
  PR merge: **Merge batches are small** (`docs/process/merge.md`). For a
  train, see "Trains" below.
- Each merge on `main`, inside a batch and between batches, follows the
  **Post-merge hold** (which runs hold, a free runner, the head is listed).
  The reads, before each merge:

  ```bash
  gh run list --workflow post-merge.yml --branch main --event push \
    --limit 50 --json databaseId,headSha,status,conclusion,createdAt,url
  bash .github/scripts/post-merge-hold.sh   # which runs hold; only exit 0 is clear
  gh api repos/NeoTech/Camcraft/actions/runners --paginate --jq \
    '[.runners[] | select(.status == "online") |
      select(any(.labels[]; .name == "camcraft-post-merge"))] | length'
  git rev-parse origin/main   # after git fetch origin
  ```

  On a side branch, the hold is that of AGENTS.md **Side branch**: the
  local batch gate on the head after a sync.
- A red run and the fix of a red main: AGENTS.md **Red main hold** and
  **Post-merge hold**.
- A run that stops, and the local batch gate of the `gate` skill that can
  replace the run: **Runner stops** (`docs/process/release.md`) and
  **Post-merge hold**. Post the result of that gate (merge commit, table)
  as a comment on #681 before the next merge.
- The hold stops merges only. Do not sit idle in the wait. Set the manual
  hold of the queue when the **Post-merge hold** stops the merges, not only
  because one run is in progress while a runner is free. Who sets it (you,
  or the coordinator on your `REQ hold`) and who clears it: **Merge queue**
  (`docs/process/merge.md`). Clear it before the fix of a red main or a
  sub-PR of a side branch merges, and before you end.

  ```bash
  coor queue merge hold --hold true --reason "no free post-merge runner"
  coor queue merge hold --hold true --reason "post-merge run of <sha7> holds"
  coor queue merge hold --hold false --reason "post-merge hold clear at <sha7>"
  ```

**Trains** (AGENTS.md **Merge trains**, **Train riders**, **Train build**,
**Train check**, **Train merge**, **Red train**). Use a train when two or
more PRs of wave 1 can merge. Read those rules; this block has the commands
only.

```bash
# 1. riders: each passes conditions 1 to 5 on its exact head; at most 20, a safety train at most 8; an outside PR only after its clean outside audit
cargo xtask merge-plan --check <N> <N> ...          # the order and the compile check
# 2. build, in a worktree, never in the main checkout
git fetch origin
git fetch origin pull/<N>/head                       # one for each rider; the commits of a fork rider are not in origin
git worktree add --no-track -b train/<n> .claude/worktrees/train-<n> origin/main
git merge --no-ff -m "Merge PR #<N> into train/<n>" <reviewed full sha>    # one for each rider, in the planned order; on a conflict: git merge --abort, the PR does not ride
git push -u origin train/<n>                         # one push, no force-push
gh pr create --base main --head train/<n> --title "train <n>: #A, #B, ..." --body-file <file>
# 3. the train check, by an agent that did not build the train
gh pr view <N> --json headRefOid,reviews,comments                    # each rider: the reviewed head, from the marker of its counted review
git log --first-parent --format='%H %s' origin/main..<train head>   # one merge commit for each rider, no other commit
git rev-parse <merge commit>^2                                       # each merge commit: the reviewed head of its rider
git log --format=%H <merge commit>^1..<merge commit>^2               # each merge commit: only commits of that rider PR (gh pr view <N> --json commits)
git show --remerge-diff <merge commit>                               # each merge commit: empty
# 4. merge: one queue entry, one merge commit, one post-merge run
coor queue merge enqueue --pr <train PR> --head <train head> --base main
gh pr view <N> --json state,isDraft,headRefOid      # each rider: OPEN, not draft, the reviewed head that the train check read
coor queue merge check --pr <train PR> --head <train head> --base main --lease-id <id>
gh pr merge <train PR> --merge --match-head-commit <train head> --delete-branch
# 5. after: each rider shows MERGED, its issues are closed, its branch is deleted
gh pr view <N> --json state,closingIssuesReferences
```

- No suite runs on a train. Do not start a gate for it. A safety train
  gets only the rows of AGENTS.md **Train check**, row 4.
- The train body has one `BREAKING CHANGE:` line for each breaking rider
  (AGENTS.md **Train build**).
- Which PRs ride and which do not, a conflict in the build (the builder
  resolves none), a `Train: <name>` line in a PR body and a red post-merge
  run of a train: **Train riders**, **Train build** (step 3), **Declared
  train** and **Red train** (`docs/process/merge.md`).
- The report names each train: its PR, its riders and its post-merge run.

**Only through the queue** (AGENTS.md **Merge queue**; `coor` skill, "Review
and merge queues"):

```bash
coor queue merge enqueue --pr N --head <reviewed full sha> --base main   # each PR, in the planned order; a stacked child with --after <parent>
coor queue merge next --base main                                         # gives the entry to merge and its lease id
coor queue merge check --pr N --head <full sha> --base main --lease-id <id>   # immediately before the merge
gh pr merge N --merge --match-head-commit <full sha of the check> --delete-branch
coor queue merge release --pr N --head <full sha> --base main --lease-id <id>
```

- **Review threads.** Each inline comment of a review is a conversation,
  and `main` refuses a merge while one is open. Immediately before the
  merge, list the open threads (the GraphQL commands are in
  `.claude/agents/PR-reviewer.md`, step 7d). Which thread holds a merge
  (only a `BLOCKER`) and when its change request ends: **Outside PRs are
  reviewed with `/review-prs`** and **An open change request wins**
  (`docs/process/review.md`). Resolve an ended `BLOCKER` thread with one
  reply that names the review. Do not resolve an open one, and do not
  merge. When merge loop
  condition 2 is true, resolve each other open thread (`SHOULD-FIX`, `NIT`,
  `checked:`, `question:`, a thread of a person), then merge. Name a
  resolved thread of a person in the merge comment.
- Merge only the entry that `next` selects. A refusal means "do not merge":
  exit code 4 (no lease), exit code 1 with `merge_hold`, a `review_required`
  answer, a manual hold.
- An entry with a `review_warning` is not merged before you read the reviews
  of that head at GitHub.
- A changed head makes the entry void: cancel it, and enter the new head
  when its review counts. If GitHub refuses the merge for the head
  (`--match-head-commit`), read the new head, cancel the entry and check it
  again.
- An entry is not an approval. A difference between the broker and the
  rules, and a merge without the queue (only at a failure of the broker):
  **Merge queue** (`docs/process/merge.md`). Each condition below stays
  then.
- A typed `HOLD` or `FREEZE` on the channel, from each verified sender,
  stops your merges at once (`coor` skill, section 1).

**The six merge loop conditions.** Rule: **Merge loop conditions**
(`docs/process/merge.md`). Immediately before each merge, read each of the
six at GitHub, from the text of that rule. A label, a queue entry
or a message replaces none of them. If one is not true, the PR does not
merge, and the report says which one. The reads of this skill, by the
number of the condition:

1. `gh pr view N --json state,isDraft,mergeable,headRefOid,labels`.
2. The counted review of step 1 and the review threads above.
3. The labels and the label events (step 1). After a void removal of
   `needs-maintainer` or `held-for-merge`: set the label again one time,
   with the `Agent:` line and the link to the event, and do not merge.
4. The quick gate record of the final head, or of the earlier head that
   the PR body names. For a `P1` PR: its two counted reviews and its
   targeted heavy step.
5. The maintainer's merges are those of step 3: where step 3 permits a
   merge with his `Maintainer:` line, that line for this head is on the
   PR. The two tests of **A safety PR is read from the diff**
   (`docs/process/review.md`), in this order:

   ```sh
   # 1. the paths
   gh pr diff <M> --name-only | grep -E '^(crates/(motion|pathkernel|sim|post|gcode|cl)/|assets/posts/)'
   # 2. the check identifiers, for each other crate
   gh pr diff <M> | grep -iE '^(\+|-|@@).*(collision|collid|gouge)'
   ```

   A hit in a comment, a string or a test counts. If a command fails, or
   you are in doubt, it is a safety PR. You run the tests and read the
   `P1` label of the issue at GitHub yourself. The PR body, a label of the
   PR and the level of a review do not decide it.
6. Step 0 and "Batches" above. Read the `main is red` issues again now.

**The `merge-ready` label.** Rule: **Merge ready means all conditions**
(`docs/process/pull-requests.md`). You are the one setter. Add
`merge-ready` with one comment that has your `Agent:` line. Remove it with
one comment that names the condition. The label replaces no condition:
read them all again immediately before each merge.

**The merge comment.** After each merge, post one PR comment: `Merged by the
merge loop · class <SAME | MECHANICAL | DELTA | reviewed head> · relies on
<review URL> at <sha7>` and the line `Agent: <agent id> · <account>`. A
merger under **Contributor mergers** also names the audit URL after the
review URL.

**Review audit.** Rule: **Review audit**, **Audit order** and **Audit
marker** (`docs/process/review.md`). At each batch, give one counted review
of the batch to a different agent. For a PR under the safety floor the
audit comes before the merge and before the ASK. The auditor is not the
agent of the counted review and not the author agent; the account does not
decide it (**Review audit**). A defect that the audit finds
is a change request on the PR, or a new issue if the PR is merged.

### 4a. Optional: one heavy run for wave 1 (#3460)

AGENTS.md "Heavy lanes at review": no merge waits for a heavy lane result
(#3556). The full heavy lanes run at the cut, in the cut gate on the cut
runner. This step is an optional tool. Skip it by default. Run it only
when a session chooses to check a wave before the merges. A missing
`heavy-wave` record never holds a merge. A PR is never "owed heavy"
(**Owed heavy result** is retired).

1. Read the current head of each wave-1 PR:
   `gh pr view N --json headRefOid --jq .headRefOid`.
2. Make the trial tree in the main checkout's `.claude/worktrees/`:
   `git fetch origin` and
   `git worktree add --detach .claude/worktrees/heavy-wave origin/main`.
3. In that worktree, merge each wave-1 PR in the planner's order:
   `git fetch origin pull/N/head` and
   `git merge --no-ff --no-edit FETCH_HEAD`. Make sure that `FETCH_HEAD` is
   the head of step 1. Never push the trial tree.
4. Run the gate there one time, in the foreground or in the background
   with a completion notice:
   `cargo xtask gate heavy --base origin/main --covers A:<sha> --covers B:<sha> ...`.
   Name each wave-1 PR. Do not add `--only` or `--failed`: the tool
   refuses them with `--covers`. The tool refuses a head that is not in
   the tree.
5. Record the result on each PR of the wave with this one comment form.
   Take the values from `covers.txt` in the run's log directory:

   ```
   <!-- heavy-wave: <tree hash> -->
   Heavy wave run (#3460) · tree <tree hash> · base origin/main <merge-base sha>
   covers: #A <head sha> · #B <head sha> · ...
   lanes: <crate> heavy: <target> ok (<secs>s) · ... (or: the wave reaches no heavy lane)
   counts: <planned> planned, <ran> ran, <ok> ok, <failed> failed · verdict PASS | FAIL | INCOMPLETE | VOID | NO LANE
   known-fail: SKIPPED (known fail, #N): <test> · ... (or: none)
   wall: <minutes> min · gate-logs/heavy-<stamp>/covers.txt
   ```

   Only `PASS` covers the heads. `NO LANE` means that the wave reaches no
   heavy lane: write "the wave reaches no heavy lane" in the `lanes:` line.
   `INCOMPLETE` (a planned step did not run) and `VOID` are no result: run
   step 4 again.
6. A red step: attribute it to one PR. Take the PR whose diff the red test
   reads. If two or more PRs reach the lane and the cause is not clear,
   take the last of them in the planner's order. Post the record with
   `FAIL` on that PR as a change request (the marker of the head, your
   `Agent:` line, the red step). You are the reviewer of this request: set
   `needs-rework` and remove `clean-head` and `merge-ready` in the same `gh pr edit` call,
   with one comment (AGENTS.md **An open change request wins**). Take that PR out of the wave. Make a new
   trial tree without it and run step 4 again for the other PRs.
7. Remove the trial tree after the run:
   `git worktree remove --force .claude/worktrees/heavy-wave`.
8. A record covers a PR only for the head that it names. A PR that has a
   new commit after the run is not covered by it. That PR still merges by
   its review: the record is not a merge condition.
9. If `origin/main` moved after the run (its sha is not the `base` of the
   record), the record is stale. Run `cargo xtask merge-plan` again for the
   merge order, as usual. The record names the PR heads and `main` base used
   for the trial tree. A clean trial merge does not establish coverage of
   the combined tree after `main` moves. The post-merge batch gate checks
   `main`, and the cut tier checks the tagged tree.
10. A wave-2 PR merges alone. It needs no heavy result.
11. The one heavy condition (AGENTS.md "Heavy lanes at review"): a `P1` PR
    under the safety floor needs its one targeted heavy step, green on its
    final head, named in the PR body or the review. Without it, the PR is
    not `merge-ready`: report it. No other PR waits for a heavy result.

**Wave 1**, in the planned order, as a train ("Trains" above), or one by
one in batches of at most four. For each PR that merges alone:

Re-read ownership and the exact PR head before merging. Leave a PR with an
active writer or reviewer out of this run. Ownership does not replace the
counted independent review, `--check` validation, or merge approval.

1. Retarget any stacked child of this PR to `main` first.
2. Run the queue `check` and read the six conditions. A PR that is a draft only because of a `conflicts` verdict is flagged
   ready after its refresh and before you read the conditions (`gh pr ready
   N`; AGENTS.md "Every PR opens as a draft"). Then merge
   with a **merge commit** (never squash or rebase):
   - our own branch (head repository = the base repository):
     `gh pr merge N --merge --match-head-commit <full sha of the check> --delete-branch`;
   - a fork PR: `gh pr merge N --merge --match-head-commit <full sha of the
     check>` (the fork's branch is not ours to delete).
   - a PR whose head is a side branch (`side/*`, the PR to `main`):
     only by the session that the maintainer's word for that PR names, and
     `gh pr merge N --merge --match-head-commit <full sha of the check>`
     without `--delete-branch` (AGENTS.md **Side branch**).
3. Confirm `gh pr view N --json state` is `MERGED`; note the merge commit.
4. About 5 seconds, then re-read the next PR's `mergeable` (retry while
   `UNKNOWN`). The simulation said it is clean; if GitHub says `CONFLICTING`
   anyway, something else reached main - move that PR to the end of wave 2 and
   go on.
5. A **breaking** PR (title with `!`, or a project-file version that older
   builds refuse) gets a PR comment noting that the next release notes must
   list it as breaking, if its merge commit has no `BREAKING CHANGE:` footer.

Do not re-review, re-gate or refresh anything between wave-1 merges.

**Wave 2**, strictly one PR at a time, in the planned order. Each wave-2
PR counts in the batch of four, and the post-merge hold applies as above.
A merger under **Contributor mergers** (`docs/process/merge.md`) runs no
wave 2.

1. Refresh it against the main of this moment: our own branch - merge
   `origin/main` into it in a worktree (never rebase or force-push; never in
   a checkout another session is using), by a subagent where the repo's rules
   say side work rides subagents (`/resolve-conflicts` contributor mode is the
   tool); a PR of a different account - only under AGENTS.md **Take over**
   (the `takeover` skill) and where the PR allows maintainer edits, otherwise
   ask the author once and leave it out of this run.
   Use the ownership guard and `/resolve-conflicts` pre-push check. Record
   one writer before dispatch and pass its record URL, identity, base and
   starting exact head. Run `cargo check --tests -p <affected-package>` for
   affected code after refresh and before push, even for SAME. Shared inputs,
   including `Cargo.lock`, select each affected package, one package at a time;
   never `--workspace` or an unqualified full-workspace build. A moved remote head or a
   rejected push is a STOP, never a force-push. Release the writer after the
   verified push; record one collaborator reviewer before any DELTA review.
   Pass the record URL, identity, base and starting exact head to that reviewer.
   Require reads before work, a re-read of ownership and head before a verdict
   or labels, and a release on completion, skip or failure. Contributor
   pre-checks claim no reviewer ownership.
2. Classify the refresh with `cargo xtask merge-plan --delta N --reviewed <reviewed sha>`:
   `SAME` or `MECHANICAL` -> merge it now (AGENTS.md says which PR comment to
   leave and when the PR is flagged ready again); `DELTA` -> one delta
   review of the remerge-diff by a different agent, as **A clean merge of
   main keeps its review** says (`docs/process/review.md`), with the
   pinning tests on the new head. Then merge. The six conditions apply to
   the new head.
3. Merge it **before** refreshing the next PR. Two refreshed PRs waiting at
   once is exactly the churn this skill avoids.
4. A PR whose refresh cannot be done in this run ends it labelled `conflicts`
   (without `merge-ready`), with one comment saying what it conflicts with.

**After all merges:**
- For each merged PR, read the issues it closed (`closingIssuesReferences`)
  and remove `in-review` and `claimed` from those issues (the merger removes
  them at the merge: AGENTS.md "Labels"). A sub-PR whose
  base is a side branch closes no issue: its issue keeps `in-review` and
  gets the comment `merged to side/<name> in PR #M; closes at the
  switch of its kind` (AGENTS.md **Side branch**).
- **Process files:** if a merged PR changed process files (`AGENTS.md`,
  `.claude/agents/`, `.claude/skills/`, `scripts/gate.*`, `xtask/`), once
  for the whole batch: run `cargo xtask process-bump` in a worktree off the
  new `main`, open and merge the one-line PR `chore(process): PROCESS_VERSION
  <n>`, then post the `PROCESS_VERSION <n>` · PR #M (each process PR of the
  batch) · what changed · what a fork must do · reload (each running
  session reloads `AGENTS.md`, `docs/process/`, `.claude/agents/` and `.claude/skills/`; a
  fork runs `fork-sync`) comment on the pinned issue #681, as AGENTS.md
  says. Never bump the file inside a PR (#1153).
- **Don't refresh the rest.** Open PRs this batch turned `CONFLICTING` and
  that are not about to merge are left alone (add the label `conflicts`,
  remove `merge-ready`; remove `clean-head` only if this account set it). They are refreshed when their turn to merge comes, or
  earlier by their author's agents under AGENTS.md "Own blocked PRs first".

For each PR that the maintainer answered **no**, or that waits for him,
leave it open and unchanged (labels too); just list it in the report.

## 5. Report

One table:

| PR | Decision | Wave / batch | Result |
|---|---|---|---|
| #N title | merger | 1 / 1 | merged `abc1234` (closes #I) |
| #M title | merger | 2 / 1 | refreshed (`MECHANICAL`), merged `def5678` |
| #L title | merger | 2 | not merged: needs the author's refresh (labelled `conflicts`) |
| #J title | merger | - | not merged: condition 3 (`needs-maintainer`) |
| #K title | maintainer | - | waits: ASK sent (loosens a rule) |

Then one line per item that needs follow-up: PRs left out at step 1 and why
(non-collaborator `clean-head`, new code since the review, needs a delta
review); each PR that waits for the maintainer and why; the batches and the
post-merge run of each; PRs that ended `conflicts`; breaking changes for the next release
notes; how many refreshes and delta reviews the batch cost (the number this
skill is meant to keep down).

**One gate per batch.** Rule: **Fixes are tested in the background**
(`docs/process/release.md`) and **Post-merge hold**. Do not start a gate
for a merge that the workflow covers. Only
when the runner is down: dispatch one gate-runner on `origin/main` after
the batch (batch tier, in the main checkout only when it is clean and idle,
inside the limit on local builds: `self-assess-compute` skill), never one
per merge. Its green result replaces the run for the hold.
