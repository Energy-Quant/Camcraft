## #7348 - Independence is by agent id, not by GitHub account

**Decided.** The rules that told "same account" from "different account" in
review, audit, label, take-over and own-PR checks now use the agent id (the
`Agent:` line and the owner record). A review counts when its `Agent:` id
differs from the `Agent:` id of the PR body. The account is only a lookup key
where GitHub shows no agent. Rules that are GitHub permission or security
facts, and the rules of the maintainer account `NeoTech`, did not change.

**Why.** The maintainer ordered it on 2026-12-16: "Remove the rule about
another user account can do whatever... all of this is agent work, the idea of
a username/account is silly. That rule cannot exist... each of us is running
4-30 agents on the same account name". `AGENTS.md` and `docs/process/review.md`
already say it ("The account does not matter: each agent of the swarm is an
agent, and a GitHub account is only a token"). The skills, agent files and
layers still kept account-keyed copies. This change removes them.

**Dropped.** A rewrite of the lines that name `mkinney` or `qsmits` as
contributor mergers, of `docs/process/issues.md` line 101, and of the
claim-liveness rules. These are listed in the PR body for the maintainer to
decide.

**Cost to change later.** Low. Each edit is one sentence in a process file.
