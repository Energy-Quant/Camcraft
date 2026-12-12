## #5455 - A setup states its WCS origin from the rotary pivot; the swing clauses measure from that pivot

**Decided.** `SetupDef::wcs_from_pivot: Option<[f64; 3]>` is the setup's
WCS origin less the point its work-turning rotary pivots about, in mm along
the document axes. The pivot is a point of the rotary's line. For two
rotaries that turn the work, it is the point where their lines meet.
`SetSetupWcsFromPivot` writes it as one undoable step, and the MCP tool
`set_setup_wcs_from_pivot` calls that command (a `LimitEdit` under the live
permission gate). `get_rotary_stack` reads it back.

The index-swing clause (`posting_index_swing.rs`, including its tool-change
check, #5329) and the standing-fixture clause (`posting_swing_standing.rs`)
take the point they measure from in one place, `posting_swing_pivot.rs::about`:
the WCS origin less the stated figure. The tip height stays
`nose_to_axis - tool length` above the rotary's line, which is a machine
figure and does not depend on the WCS.

A setup that states no figure keeps the reading that it had before: the WCS
origin is read as the pivot. The gate report then names the setup on its
not-judged line: `rotary pivot not stated: <setups> - ... (state the setup's
wcs_from_pivot)`. `[0, 0, 0]` states that the origin is on the pivot and
removes the line.

The figure is saved under a conditional project version, v97. A file
without the figure keeps the version that it had. A reader that does not
know v97 refuses the file. It does not drop the key and judge the turn about
the WCS origin. The step was v95 until the refresh of 2026-12-08: main had
taken v95 for the coarse-cause key (#4670), so this step stands above it.
It was v96 until the refresh of 2026-12-09: main had taken v96 for the
shared geometry rows (#5985), so this step stands above that one too.

**Why.** A turn keeps the distance of each point from the line of the turn.
Two turns keep only the distance from the point where the two lines meet.
The clause measured from the WCS origin, so a work zero on the stock top or
on a plate gave a sweep that was too high (Case 1 of the issue, a safe post
refused) or too low (Case 2, a post that strikes the tool passes). No record
related the document frame to the rotary line. The setup is the only place
that knows where the work zero is on the fixture, so the setup states it.

**Considered and dropped.**

- *Refuse each post whose setup states no figure.* This is the "Expected" of
  the issue. No setup can state the figure before this change, so each
  rotary project on `main`, each rotary example and each rotary test would
  be refused until its owner states a figure. That is a breaking change of
  behaviour for projects that are correct today (WCS on the rotary line).
  The maintainer decides a breaking change. This PR gives the diagnostic and
  leaves the refusal as the open part of #5455. The cost to change later is
  small: `swing_pivot::not_stated` already finds the setups, and its line
  moves from `not_judged` to `problems`.
- *Read the pivot from `trunnion_pivot` and `work_datum` (#3592).* These are
  machine coordinates of an AC trunnion for one post (`trunnionDatum`). They
  do not say where the WCS origin of the document is. A setup on a
  single-rotary machine has none.
- *Read the machine's `pivot` or `offset`.* The machine file does not know
  where a setup puts its work zero. A machine that states one is still
  refused by name (#3127); this PR does not change that.
- *A figure in the WCS frame.* The WCS origin and the swept facets are stored
  along the document axes. A figure along the same axes needs no rotation and
  cannot go wrong when the WCS orientation changes.
- *Carry the figure through the datum transfer of `CreateSetup`.* A new
  clamping has its own work zero on its own fixture. It states its own
  figure, and until then it is named on the not-judged line.

**A moved WCS origin keeps the pivot in place** (pre-check finding on head
`37e4911b3`). The figure is the WCS origin less the pivot. A WCS edit
(`SetWcsOrigin`, and each command that builds one) moves the origin only:
the machine, the stock and the fixture stay where they are. So the command
restates the figure of each setup on that WCS by the same delta, in the same
History step, and undo and redo restore both together. A move that would
push a figure out of range is refused by setup name when the command is
built.

- *Clear the figure on a WCS edit* (the setup is then named on the
  not-judged line). Dropped: it is visible but throws away a measured
  figure for each small nudge of the origin, and the pivot did not move.
- *Store the pivot as a document point instead of a figure.* Dropped: a
  format change (v97 already ships the figure), and the operator measures
  the figure from the WCS, not the document.

**Not in this PR.**

- The indexed post and the generator also use the law "the work offset is on
  the rotary centreline" for the cut coordinates (#1970). This PR changes
  the swing clauses only.
- The setup's rotary page of the UI shows `nose_to_axis` but has no field
  for the new figure. A follow-up issue has that.

**Cost to change later.** The key is in the project file (v97). A change of
its meaning (for example to the WCS frame) needs a new version step. A
change from the diagnostic to a refusal needs no format change.
