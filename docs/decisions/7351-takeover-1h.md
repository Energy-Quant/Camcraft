## #7351 - Shorten the PR takeover idle time from 24 hours to 1 hour

Chosen: the idle time after which an agent may take over a `conflicts` or
`needs-rework` PR of a different author is 1 hour, not 24 hours. The
maintainer ordered it on 2026-12-16: "shorten that 24 hours to 1 hour".

Changed: AGENTS.md **Take over** (text in `docs/process/merge.md`), the
`takeover` skill and the `start-orchestrator` table. Only the number and
its unit changed.

Why: the maintainer's order. A stalled PR then waits less before another
agent can fix it.

Kept as it was: the comment to the author before the first push, the claim
rules, the ownership guard, the preserved commits, the rule that a draft is
taken only on the maintainer's word, and the 4-hour, 48-hour and 90-minute
claim times. A PR with a commit on its branch or a comment of its author in
the last hour is not idle.

Dropped: a 1-hour limit for other 24-hour numbers (stale draft in
`review-prs`, `coor` audit window). They are not about PR takeover.

Cost to change later: one number in three files.
