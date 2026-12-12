## #3754 - The Adaptive ring fallback takes the start side, and the fallback count is per area

Each entry below is a decision that the worker took without the maintainer.

### 1. This PR has the two moved fixes and their pins. It does not move the callers.

**Decided.** The PR has the fix of #3616, the fix of #3622 and their pins. It
does not move a caller of `level_rings::ring_plan` or `level_ring_plan`, and
it does not remove these functions. The PR uses `Refs #3754`, so the issue
stays open.

**Why.** The issue tells each caller to take its rings from `ring_set`, its
links from `ring_links` and its entry from `ring_entry`. On `main`
`0f58769fa` only `machining2d/ring_links.rs` exists. There is no `ring_set`
module and no `ring_entry` module, and the 2D Pocket (`pocket.rs`) calls
`ring_plan` too. The plan changed after the issue was written: the
maintainer moved the 3D Pocket part to #4887 and the 2D Adaptive part to
#4895 (path kernel, one switch for each operation). To make `ring_set` and
`ring_entry` here is a new design that this issue does not give, and it is
the work of those two issues.

**Dropped.** (a) To write `ring_set` and `ring_entry` in this PR: an open
design under the safety floor, in conflict with the path kernel plan. (b) To
rename `ring_plan` and to call that "moved": no change of substance.

**Cost to change.** None. The callers can move later, and the pins of this PR
hold their output.

### 2. A fallback level of the 3D Adaptive is cut as the Offset rings strategy cuts it

**Decided.** In `machining3d/hsm.rs` `plan_level`, a planar level that the HSM
plan hands to the Offset rings takes the start side of the level
(`level_side::fallback_rings`). Auto returns the passes of the planner's own
fallback and does not plan again, so Auto is byte-identical. Inside and
Outside plan the rings with `level_ring_plan`, at the load step, with
strategy Offset rings. The air entry follows the same law as the ring
strategies (`air_start` on the stock outline of the start side).

**Why.** The Offset rings strategy with a start side is shipped and pinned
(#3361). A fallback level that uses the same planner, the same step and the
same entry law adds no new path shape. Only the levels that fall back change.
The HSM levels do not change: the HSM spiral has no ring order.

**Dropped.** To give the start side to the HSM planner
(`adaptive_ordered` with a region and a start): this changes the HSM plan of
each level under Outside (the air plan), which #3616 does not ask for.

**Not changed.** The levels on the rotary wrap and the rest pass keep Auto,
as `start_side` already decides.

**Cost to change.** One function (`fallback_rings`) and its call.

### 3. A fallback level with a start side says so, for its level

**Decided.** A fallback level whose rings are not the Auto rings writes one
note: `Z <z>: Pass start <side>: the Offset rings that cut this level in
place of the HSM plan start on that side`.

**Why.** The path note `PASS_START_ADAPTIVE_NOTE` says that the HSM plan does
not use the choice. Without a note for the level, the changed order of a
fallback level is silent. The note has no counted words, so the fallback
count does not change.

**Dropped.** A change of the text of `PASS_START_ADAPTIVE_NOTE`: that text is
still true for the HSM levels.

### 4. The fallback count is one for each area or level

**Decided.**
- Do not touch, ring strategies (`pocket_avoid_level.rs`): a fallback of the
  completeness guard is written for its level, with the prefix `Z <z>: `
  (the form that the 3D Pocket already uses). Two levels with the same uncut
  area give two notes and count as two. Before, the second equal note was
  dropped.
- Adaptive ring fallback with a guard fallback (`pocket_hsm_start.rs`
  `area_notes`, used by `rings` and by `adaptive_ordered`): the Adaptive note
  is the one counted note of the area. It ends with `in the Auto order
  instead`, which is the order that was cut. The guard's note keeps its words
  and its area, and loses the counted words (`pass_start::uncounted`). The
  cause of the warning is `Adaptive`.
- The same rule holds for a fallback level of the 3D Adaptive whose guard
  falls back.

**Why.** The maintainer's record on #3754 says: the number is the number of
areas (or levels) that fell back. The count is read from the notes
(`rings_fallbacks`), so the notes must have one counted note for each area.

**Dropped.** A counter next to the notes (a new field on the toolpath): a
format change of the saved toolpath for the same result.

**Limit.** No known geometry makes the completeness guard fall back. The two
#3622 pins are on the functions that write the notes, not on a generated
path.

**Cost to change.** The note texts are parsed by `rings_fallbacks` and
`pass_start_fallbacks`. A change of the texts must keep both counters.
