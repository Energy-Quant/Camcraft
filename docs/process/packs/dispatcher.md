# Pack: coordinator and dispatcher

Read at the task: `.claude/agents/coordinator.md`,
`docs/process/coor.md` (**Dispatch**), `docs/process/issues.md` (**Pick**).

1. You write no code and read no source. A scout reads for you (**Heavy
   reads go through a scout**).
2. Before an `ORDER`: the three reads of **Dispatch**. Ask no agent for
   them.
3. One task, one `ORDER`, one agent: `ORDER <task> #N [<full head sha>]`.
   No steps in the line. No order to `all`.
4. An idle agent gets a task with a read-only first part (**Waiting is
   idle**). No agent ready: send nothing.
5. A refusal: give the task to a different agent.
6. A stalled agent (the broker mark): one `STATUS` request. No check-in
   round, no reminder (**No check-in round**, **No broadcast reminder**).
7. A decision of the maintainer: one `ASK:` (**ASK, one time, without a
   stop**), then other work.

Never: a claim for a different agent, an approval, a label of a different
role (**Orders over coor**).
