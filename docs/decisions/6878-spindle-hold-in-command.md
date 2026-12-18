## #6878 - the spindle hold rides the ChangeTool command

**What was decided.** The hold of a stated speed to the mounted machine's
spindle maximum moved from the GUI's spindle row into `ChangeTool::new`
(`commands/tool_hold.rs`). The command stores the held speed and carries
the note; the UI status line and the MCP `edit_tool` reply (`note` key)
show the same line. The GUI's tool row drops its `hold_to_machine` call.

**Why.** The issue's Done means: the UI and MCP store the same rpm for
the same input on the same machine, and the note shows in both. Before
the fix the GUI's spindle row floored the typed speed to the machine's
maximum before it built the command, while MCP `edit_tool` stored the
speed as stated - the same input stored a different speed on the same
machine. The command itself carried no hold: the pins that drove
`ChangeTool::new` directly ran red on the baseline, storing the stated
12000 rpm on a machine whose maximum is 10000.

**Considered and dropped.**
- Feed scaling (the #6537 catalog clamp scales the feed to keep the chip
  load): dropped - the GUI's edit hold keeps the feed today, and the Done
  means pins the rpm. The catalog-add clamp keeps its own rule (#6537).
- Holding in `judged`, `assembled` and `seeding` (the ReshapeTool,
  assembly and material-seed constructors): dropped - outside the issue's
  scope; those paths keep their current behaviour and the machine check
  still holds an over-limit post.
- The per-operation spindle override row (`EditOperationSpindleRpm`):
  dropped - a different command; its row keeps its hold. One later issue
  can unify it the same way.
- Refusing an over-limit edit instead of holding: dropped - the GUI holds
  today, and the issue asks to move that hold into the command, not to
  change it.
- Holding to a maximum below 1 rpm: dropped - such a maximum holds no
  usable speed; the tool stays as stated and the machine check holds the
  post (the GUI's old hold would have stored 0).

**Delta - the fix of the #7569 review.** The review of the shipped head
found four blockers and three should-fixes. The decisions, with what
was dropped:

- **The suggestion is judged on the operation's setup machine**
  (`ApplyCuttingData`): its tool half is built with `ChangeTool::judged`
  - no hold. `cutting::suggest` already judges the suggestion on the
  operation's own setup machine, so the pair that lands is the pair the
  suggestion computed; a hold there reads the ACTIVE setup's machine and
  caps the suggestion against a machine the operation does not run on.
  The hold stays on the two user edit paths (`edit_tool`, the GUI tool
  row). Dropped: teaching `hold` which operation triggered the edit -
  the tool command must not know operations. Dropped: keeping the hold
  and reporting the capped pair - the suggestion is the system's own
  recommendation; capping it against another machine was the finding.

- **A speed edit that pushes the chip load over the table is refused**
  (`hold`): before the held pair lands, the edit checks every operation
  on that tool without its own spindle speed: the chip load at the held
  speed - feed / (held speed x flutes) - must not pass the material's
  stated upper limit (the fz10 window maximum times the diameter's chip
  scale - the same table the suggestion reads). Over it, the edit is
  refused by name (the operation, the feed, the chip load) and the tool
  stays as it was; the post stays refused by the machine check, as on
  main. An operation with its own speed is skipped: it states its own
  pair. A stated speed inside the maximum stays the user's stated
  choice - the table is a recommendation there, as on main. Dropped:
  scaling the feed to keep the chip load (the #6537 composite) - a
  silent feed change on a speed edit surprises, and the Done means pins
  the rpm. Dropped: a general post-time chip-load law - wider scope;
  the edit-time refusal is where the pair lands.

- **A tap's digest reads the tool speed** (`operation/stamp_tool.rs`):
  a tap's generated path reads the speed (its feed is the speed times
  the pitch), so the Tap clause digests `tool.rpm`: a speed edit moves
  the stored path stale, and the post refuses it until the operation
  regenerates. The doctrine stands - a tool digests only what its kind
  reads: the milling kinds still digest no speed (no one-time churn for
  them). Dropped: a post-time compare of the cached feed against pitch
  x speed - the digest route reuses the existing stale machinery and
  names the operation at regeneration.

- **An unchanged edit adds no history entry** (both execution arms):
  the final edit is compared with the current tool before
  `History::execute`. An edit that lands on the tool's current speed (a
  re-entered over-max value that holds to the speed the tool already
  runs) shows the note but adds no undo entry and clears no redo.

- **The `Unknown` row follows the held speed**: the cap runs before the
  command is judged, so the one follow inside the judge reads the held
  speed: an explicit `Unknown` row carries the held speed - a later
  material change cannot restore a speed above the machine's maximum.
  Dropped: a second follow after the cap - the judge's follow moves the
  rows once, and its guard returns when the rows have moved, so a second
  pass could never rewrite them (the first GREEN run proved it: the row
  kept the stated speed).

- **The pins**: the cross-setup suggestion pin, the chip-load refusal
  pin (with the override-skip and the in-range stated-choice guards),
  the tap-digest pin (with the milling no-churn guard), the Unknown-row
  pin, the GUI status+history pin, the undo/redo and save-open pin, and
  the posted-speed pin (the override wins).

**Cost to change later.** The hold is one step (`ChangeTool::cap`)
called from `ChangeTool::new` before the judge; moving it back to a row, widening it to
the other constructors, or scaling the feed is a local change plus its
pins (`spindle_hold_*` tests). The chip-load refusal and the Tap digest
clause are each one local edit with their own pins.