## #5762 - Read-back B1: the expected plan is built from the CL toolpath, in `camcraft-gcode`

**Decided.**

- `camcraft_gcode::readback::plan_op(path, facts, frame)` turns the verified `cl::Toolpath` of one operation into an `OpPlan`: tool, clearance and retract heights, work offset, pass depths, holes (canned cycles with position, `r_z` and bottom), the axis travel envelope and the moves in the work frame (millimetres). The plan is plain data and never reads the posted text.
- The plan lives in `camcraft-gcode`, not in `camcraft-sim`. The later rules read `ParsedProgram`, its line map and the source text, which this crate owns, and `app` and `simview` already depend on it. `camcraft-gcode` cannot call `camcraft-post`, so the arc extreme points (the points where an arc crosses an axis direction of its own plane) are written fresh from circle geometry in this crate. No new dependency edge.
- Degenerate input is a named error, never a panic: `Empty`, `NonFinite { at }`, `Unchained { at }`, `BadFacts`, `FlippedToolAxis`, `Unsupported { what }`. A path with a tilted or rotary move, cutter compensation, a threading cycle, a probing touch or a plasma cut is `Unsupported`: the gate (later PRs) treats it as "not checked", never as passed.
- The envelope includes the quarter points of each arc, so a chord-only envelope cannot under-state a half circle. The envelope is measured on chords of 0.002 mm sagitta.
- A frame that turns the tool axis over (`sign[2] < 0`) is refused by name. For the in-plane axes the arc sense flips when exactly one of the two signs is negative, the same law as `NcFrame::move_to_world`.
- This PR changes no posted byte and adds no gate. Nothing calls `plan_op` yet; the callers come with B2 and B3.

**Why.** The read-back gate (#5761) must judge the program against what the toolpath planned, not against the program itself. One plan type that every rule reads keeps the rules small and testable.

**Dropped.**

- A plan built from the posted text or the post records: it would repeat any post fault inside the expected value.
- A new test binary per rule: the read-back suite is one binary (`tests/readback`), because the rules use both readers; the two existing suites are one per reader.
- Mapping the arc quarter points with the `camcraft-post` helper: the crate edge would be new.

**Cost to change later.** Low: the plan is plain data with one constructor. The pinned test values come from the golden `.cl` files, by hand.
