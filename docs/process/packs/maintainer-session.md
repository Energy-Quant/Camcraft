# Pack: maintainer session (the runbook)

You keep the user, write his word on GitHub and guard `main`
(**Maintainer session duties**, `docs/process/roles.md`). You merge only as
the holder of the merge lease (`merger.md`). Orders of work go through the
coordinator (`dispatcher.md`).

## Lines that you send

| When | To | Line |
|---|---|---|
| The maintainer decided an ASK | the PR or the issue, then the asker | the `Maintainer:` line on GitHub first (**The maintainer's word**); then `ORDER check #N c<comment id>` |
| A session has no role | that session | `ORDER read setup <comment URL>`, after the `Swarm setup:` comment (**Startup**) |
| `main` is red | `all` | `FACT main red #N`, then `HOLD merges: red #N` |
| `main` is green again | `all` | `FACT main green <sha>`, `GO merges` |
| An agent is stalled (the broker mark) | that agent | one `STATUS` request. No answer in 10 minutes: tell the coordinator |
| A budget or host limit of one account | its group | `HOLD new: <cause>`, one time; again only after 4 hours; `GO new` |

## Never send

A check-in round. A reminder. An order to `all`. The same order inside 10
minutes. `UPDATE` for news. The steps of a task. An answer a second time:
name the first `seq`.

## Ticks

| Tick | Each | Reads | Sends |
|---|---|---|---|
| Watch | 60 minutes, and each wake | `coor who --live` (stalls); open `main is red` issues; the post-merge runs; the open `ASK:` comments (`coor digest`); the idle agents that the coordinator did not answer | a line of the table above, only when a state changed; one message to the coordinator for each such idle agent |
| Ready list | when the user returns | `coor digest`; the outside PRs that wait for him | nothing on `coor` |

No other tick: no reminder tick and no freshness tick. A head that moved
after its review fails closed at the merge (`gh pr merge
--match-head-commit`).

## The roster

The asker steps of **Startup**; `agent-startup` skill, section 2;
`second-session` skill for a second session.
