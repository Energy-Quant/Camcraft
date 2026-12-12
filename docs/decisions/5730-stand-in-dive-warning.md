## #5730 - A stand-in axial dive on a planar ladder is an operation warning

**Decided (unattended, the recommended option of the issue):** when the asked
entry does not fit at a level of a planar (2D) ladder that is not start-side -
a Helix where no helix and no 3 deg ramp fit, a Ramp at a set angle on a first
cut too short for it, the level-transition Ramp on a first cut too short for
it, an Arc lead that does not fit - the substituted axial dive into the stock
(`descent_dive::substituted_dive`) now adds one marker note
(`STAND_IN_DIVE_NOTE`), and `entry_warnings` turns it into one advisory
operation warning, `Warning::StandInDive { at, dives }`. Its text names the
stand-in axial plunge at the plunge feed and counts the named dives; the notes
still name where each one dives. The posted motion does not change. On a
start-side ladder (`cleared_links`) the dive keeps the #3884 marker
(`EntryStandIn`), now also for the helix-crosses-an-earlier-cut dive and the
bore-side dive, which call `substituted_dive` directly.

**Why:** the dive is legal for a centre-cutting tool, but it is not what the
user asked, and a note alone let Verify return ok (Prime Directive: a silent
wrong answer is the worst failure). A warning that Verify shows, as #3884 does
for start-side passes, is the issue's recommended option. The warning is
advisory (does not hold the post): the path is verified by the collision and
stock laws like any other, and a non-centre-cutting tool is already refused by
name or held by `CenterCutPlunge`.

**Not a stand-in:** the selected Plunge whose disc has no room off the wall
(`PLUNGE_NO_ROOM`, "the disc fits nowhere here") dives as asked; it gets no
`StandInDive` warning on a plain ladder.

**Dropped:** (1) reuse `EntryStandIn` - its text is about "Pass starts at" and
advises an Arc from the air outside the stock, which is wrong on a plain
pocket. (2) The other option of the issue, stand the arm down to a helix and
else refuse by name (as #5612 does for the no-angle Ramp) - it changes posted
motion and refuses pockets that cut today; it stays open as a later choice.
(3) The 3D ladder's dive (`machining3d::level_ctx::substituted_dive`) - out of
the issue's scope (planar ladders).

**Cost to change later:** small. The marker is one `note_once` in
`entry_warn::mark_dive`; the warning is one `Warning` kind (sim), listed in the
app (MCP `stand_in_dive`, NC-sim checks, warned moves) and UI (advisory class,
line key 232) matches. A later refusal arm replaces the dive and the warning
goes quiet by itself.
