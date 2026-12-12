## #5504 - The Jobs and Checks tabs of the Issues card

Agent: the issue worker of the account qsmits (Opus), unattended. Built on
#5503 (the Issues card, PR #5693), #4444 (live progress and cancel, PR
#5686) and #4480 (the stored Failed state, PR #5526), all on main.

**What was decided**

- The card's tab row has three tabs: "Issues N" (#5503), "Jobs N" and
  "Checks". The open tab is view state in egui's memory, never a command
  and never in the project file. The card opens on Issues.
- **Jobs tab.** One row for the running generation: "running", the
  operation, the time it has run (m:ss), the amount ("42 %", or "step 7"
  when the generator gave no total) and a bar (filled to the percent, or
  a sweeping segment with no total, as the view overlay of #4444), and
  Cancel. One row for each waiting job ("waiting", its place) with Cancel.
  Then the failed and refused operations, then the end of each recent job.
- **Cancel in a row stops that job only.** It sets the job's #4444 cancel
  flag (the worker stops at its next cancel point and lands nothing; the
  old path stays), and the queue goes on (`GenJobs::cancel_running`). A
  waiting job's Cancel takes it out of the queue (`GenJobs::unqueue`). The
  view overlay's "Cancel generation" keeps its #4444 meaning (it stops
  the running job and drops the queue). The status line says what was
  cancelled, with the same words as #4444.
- **Failed and refused rows come from the one operation state** (#5488,
  with #4480's `Word::Failed`), the same source as the Issues tab: failed
  for `Word::Failed` (with its stored reason), refused for
  `Word::PostRefused` and `Word::Blocked`. These are exactly the
  operations that the Issues tab lists as failed, so the two tabs agree
  in every case: an input edit or an undo clears both, a deleted
  operation leaves both, a foreground failure shows in both, and a
  cancelled re-run after a failure keeps the failure in both. The row
  says "see Issues" (the status line is overwritten by the next message;
  the Issues row stays).
- **Failures that no state records** (the worker stopped or could not
  start, a result discarded because the operation changed while it ran,
  a staged failure for inputs that changed meanwhile) are kept by
  `gen_worker::ended`. They have no cap and no timer: they stay until the
  operation generates again or is deleted. A deleted operation's ends are
  freed at the next document change, and a new or opened document frees
  every end of the old one, so no entry outlives its operation. Their row
  carries the whole
  cause and names no Issues row (there is none).
- **Short log.** Generated and cancelled ends show for 8 s and are capped
  at 6. A failure never enters this log, so no cap and no timer can hide
  one.
- **Tab label.** Failed and refused are counted apart, in the Issues
  tab's words: "Jobs 0 · 1 failed", "Jobs 0 · 1 refused", "Jobs 1 · 1
  failed · 1 refused".
- **Header.** While a job runs and the Issues or Checks tab is open, the
  tab row shows "Calculating Contour1 · 0:42 · 42 %", the bar and Cancel
  at its right (revD-1). On the Jobs tab the row has them, so the header
  does not repeat them.
- **Folded pill.** The running job follows the counts on the pill's line:
  "1 failed · 1 note · Generating Contour1 42 %". The kit pill is at most
  40 % of the view wide and cuts the end of its line, so on a narrow view
  it cuts the job's words, never a failed count.
- **Checks tab.** Three rows: Collision (tool, shank, holder and rapids
  against part and stock, crossings, avoid faces, undercut lifts, stock
  chamfer and deburr breaks), Machine travel, Fixture. Each shows a glyph
  and a word: passed, failed, did not run.
  - Collision and fixture read the warnings each generation stored on its
    toolpath that block the post (`Warning::blocks_post`), the same laws
    the post gate runs. One exhaustive match (`issues_card/check_class.rs`,
    review of #5700) places every warning kind: collision (including a low
    first traverse into the stock and the finish envelope), fixture (a
    fixture, a low first traverse into a fixture, a traverse under the
    table), unjudged (a non-finite path, unjudged rest: no check passes for
    that operation) or advisory (the kinds that never stop the post). A
    new kind does not compile until it is placed, and a test pins the
    split against `blocks_post` for every kind. Machine travel reads
    `posting::machine_checks`, the source of the status line's machine
    vote.
  - **A check passes only when it judged every operation** (each has a
    current toolpath: up to date, review or post refused) and found
    nothing. With a stale, never generated or blocked operation it says
    "did not run" and names how many. A hit fails it even then.
  - No machine: travel and fixture "did not run" (the Issues tab's note
    says the same). Travel is judged for each setup against its own
    machine, so one setup without a machine (or with a machine file that
    did not load) makes travel "did not run" ("1 of 2 setups have no
    machine"), unless a judged setup already fails it. A machine kind that leaves an axis outside its check
    (the #669 notes) is "did not run", with the notes, never passed.
  - The rows are computed only when their inputs change (the travel check
    walks every move). `State` owns the cache (`checks_cache.rs`), keyed
    by the inputs themselves: for each operation its name, state word,
    stored generation stamp and warning counts, and each setup's machine.
    Not `doc_version`, not a widget (#2238 frame-cost rule); a counter test
    and a changed-input test pin it. The tab label says "Checks · 1 failed" when a
    check fails, so a failure shows without opening the tab.
  - The post gate stays the one binding verdict; the tab never lifts it.

**Why**

The user wants job progress in the bottom middle window for the v0.30.0
cut, and revD-1 draws "Issues 3 · Jobs 1 · Checks" with "Calculating 2D
Pocket1 · 0:42", a bar and Cancel. Reading the existing sources (the
#4444 progress, the stored warnings, the machine vote) adds no second
truth.

**Dropped**

- Row Cancel with the overlay's meaning (also dropping the queue): in a
  list with one Cancel for each job, a Cancel that removes other rows is a
  surprise.
- Running the full post gate (`verification_report`) for the Checks tab:
  it runs the stock sim, too slow for a tab; the stored warnings are the
  same laws at generation, and the gate still runs at post.
- An ended-job list with a timer for failures too: a failure that leaves
  by itself is a softened failure.
- A Jobs list of failures of its own (the first version of this PR): it
  kept a failure after an input edit or an undo had cleared it in the
  Issues tab, kept a deleted operation's row, missed a foreground
  failure, and lost a failure behind a cancelled re-run. One source (the
  operation state) removes all four. Its cap could also evict a failure.
- One "failed" count for failed and refused: the rows say "refused", so
  the label says it too.
- An "OK" ink for passed: the theme has none; passed shows in the text ink
  with its glyph and word.

**Cost to change later**

Small. Each tab is one file (`issues_card/jobs.rs`, `issues_card/checks.rs`);
the ends are one file (`gen_worker/ended.rs`). `land_generation` moved
to `gen_worker/land.rs` unchanged apart from the Jobs log, so that
`gen_worker.rs` stays under the 400-line law.
