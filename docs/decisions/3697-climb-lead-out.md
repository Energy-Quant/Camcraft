## #3697 - `PreserveClimb` refuses a pass whose reversed plunge is on the contour

**What was decided.** Two rules.

- The caller states the pass ends. `MirrorMode::PreserveClimb` takes a
  `PassEnds` next to its `PassFamily`. `PassEnds::Symmetric` states that
  each pass leaves its cut as it enters it: a lead-out that matches the
  lead-in, or no lead at either end. `PassEnds::Unstated` is refused by
  name.
- The moves are checked too. The end of a pass must not stand within 2 um
  of a cut move between the first and the last cut move. This refuses a
  closed contour with a lead-in and no lead-out, also when the caller
  states `Symmetric`. The existing law of one shape and one length stays.

**Why.** The old law compared only the shape and the length of the first
and the last cut move. A closed contour whose last edge is as long as the
lead-in passed, and the reversed plunge was on the contour at full depth.
On an open pass, a lead-out and a last edge are the same moves. Only the
caller knows which it is. `PreserveClimb` has no caller yet, so the new
argument changes no shipped output.

**Dropped.** A tag on each lead move: it changes the `Move` record and
each generator (see #3011). The statement without the check of the moves:
a wrong statement would then pass the closed contour. The check without
the statement: it cannot see the open pass.

**Cost to change later.** The check and the type are in the two mirror
files of `camcraft-cl`. If the generators mark their lead moves, the mark
can replace the statement.
