## #5945 - Own blocked PRs first: skip a PR that waits on a different agent

**What was decided.** The rule **Own blocked PRs first** (`docs/process/issues.md`) gets one narrow exception, **Waits on a different agent**. An own PR does not block new work when it waits only for the action of a different agent (a lease that a different agent holds, a missing review, a parent PR that is not merged), when GitHub or `coor` records that wait, and when the wait started more than 30 minutes ago. A PR with an open change request, a failing gate of its own branch, or an open finding for its author is not covered. The agent sends one `coor` line that names the PR and what it waits for. The start of the wait is the UTC time of the record that names it (the `coor` lease or slot, the review request or comment, the PR body or comment that names the parent PR). The rule text is only in `docs/process/issues.md`. Two lines that stated the rule without the exception were aligned: `.claude/skills/work-issue/SKILL.md` (step 0, skip list) and `.claude/agents/issue-worker.md` (the check before a claim).

**Why.** The maintainer decided it on #681 (https://github.com/NeoTech/Camcraft/issues/681#issuecomment-7465591909, question dialog, 2026-12-06). Agents idled while their own PR waited for a different agent, although free issues waited (example #2032). The agent cannot fix such a PR itself, so the wait gives no work and only stops the flow.

**Considered and dropped.**
- No time limit: an agent could skip a PR at once and leave short waits unwatched. The maintainer set 30 minutes.
- A wider exception (each PR that the agent thinks is blocked): it lets an agent skip its own findings or its own red gate. Dropped; only a recorded wait on a different agent counts.
- A new label for a skipped PR: more label churn and a new label meaning. The `coor` line is enough.

**Cost to change later.** Low. One sub-bullet in `docs/process/issues.md` and two cited lines. A stricter or looser limit changes the 30 minutes in one place.
