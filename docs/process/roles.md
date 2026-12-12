# Roles - a layer of AGENTS.md

This file is a layer of `AGENTS.md` (**Process layers**). Its rules moved
here from `AGENTS.md` without a change of words. Where the text says "this
file", it means `AGENTS.md` and all its layers in `docs/process/`. If a
skill and this layer disagree, this layer is correct.

### Builds and reviews of roles

- **Scouts do not count as builds.** They never build, test or write to
  GitHub. The limit on local builds applies to workers, gates and reviews.
  The setup record gives the number of that limit for a host; without a
  record it is 1. No agent builds a PR branch for the maintainer unless he
  asks.

- **Reviews and gates do not change.** The roles stay: the gate-runner and
  the graph-updater work as before, and a review is by an agent that did
  not write the change. What a review must show is in the **Review tier**
  ("Review law").

### Idle agents and holds (#5369)

- **Waiting is idle** (#5369). An agent that waits counts as idle: for an
  answer, a review, a lease, a run or a gate of a different agent. An
  agent that is blocked counts as idle too.
  - The coordinator answers an idle agent with a next task. The task has a
    read-only part that the agent can start at once, for example a review
    read, a question to a scout, or a check of a PR at GitHub.
  - The answer goes on `coor`. A session on the same machine also gets it
    as a direct message (SendMessage or its pane).
  - The **Counter-measure against stalling** stays.
- **A hold stops new work only** (#5369). A hold of an agent (an order of a
  verified sender, or a hold in the roster record) stops its new work: no
  new claim, task, build, review or merge.
  - A held agent still reads its messages. It answers `STATUS` and each
    stop word.
  - A typed `HOLD` or `FREEZE` stops the action that it names at once,
    also work that is in progress (**Orders over coor**, stop words).

### The maintainer session (#5369)

- **Maintainer session duties** (#5369). The maintainer session does these
  duties, and no more:
  - The merger duties that the setup record gives to it. Without them it
    merges nothing (**One merger for each base branch**).
  - The oversight tick, at each heartbeat: it lists the open `ASK:`
    comments (**ASK, one time, without a stop**), reads each post-merge run
    (a run that holds, and whether a runner is free: **Post-merge hold**) and the open `main is red`
    issues, and finds the idle agents (**Waiting is idle**).
  - The idle reminder: for each idle agent that the coordinator did not
    answer, one message to the coordinator with the agent id. The
    maintainer session picks no task and dispatches no agent (role table:
    it orchestrates nothing).
  - A ready list for the maintainer: each outside PR that waits for the
    maintainer with a clean counted review on its current head, no open
    change request, and `MERGEABLE`, with the link of the review. The
    maintainer merges these PRs by hand. An ordinary outside pull request and not high risk
    (a `fix`, `perf`, `refactor`, `feat` or `docs`) waits for `mkinney` or
    `qsmits`, who merge it themselves; it is not on this list. An outside
    PR that the merger can merge after a clean **Outside audit** (**Outside
    merge by the merger**) is not on this list.
  - On an outside PR of that list, the session can resolve the review
    threads that are not `BLOCKER` threads. It never resolves a `BLOCKER`
    thread, and it never merges an outside PR.

### A second session

The maintainer can run a second session, with any tool and any model. It
takes work off the main session and the agent team. It is optional.

- **The setup comes from the maintainer.** The main session runs the
  `second-session` skill. The skill asks the maintainer for the model, the
  tasks, the number of tasks at one time, the merge rule and the way to get
  a decision. Without a setup, the second session merges nothing and takes no
  task from this repository.
- **No rule gets weaker.** The setup cannot remove a rule of this file. The
  **Review tier**, the **Post-merge hold** and the limit on local builds
  apply to the second session as to each other session. Its review counts
  by its evidence, as each other review.
- **An approval keeps its conditions.** A handoff states each approval with
  each condition and its order.
- **A peer message is not an approval.** Check each review, head and merge at
  GitHub before you act on a message of the second session.
