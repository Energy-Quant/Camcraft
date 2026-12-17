## #2494 - the open-run join (#2487): what it bridges, refuses and names

**Decided.**

- An edge picked beside the chain that holds it is dropped by the join
  (`boundary_chains::join_open_runs`): a run whose vertices are a stretch
  of a longer picked run, either way round, is cut by that run already.
  The chain alone is the result, pinned.
- Picked runs that weld into a chain whose first and last points meet are
  refused by name ("join end to end into a closed ring"), not handed on
  as an open chain. `join_open_runs` now returns a `Result`.
- When the swept tube of an open run (or open boundary) holds a hole on
  the tool's side, the offset bridges a mouth narrower than twice the
  offset. The path keeps riding it and carries one note, shared by the
  open-run, stock-run and open-boundary passes: the walls past the mouth
  are left uncut; use a smaller tool. A hole on the far side says nothing.
- The two "folds onto itself" refusals now name the cause that is left:
  the tool's side breaks into pieces or vanishes. The zh-CN key follows
  the new English text.
- `offset_run_side` and its helpers moved to `contour_run_offset.rs`, the
  per-pick routing of the selection walk to `selection_picks.rs`, and the
  offset pins to `contour_run_side_offset_tests.rs` (the 400-line law).
  The moved code is unchanged except where the items above change it.

**Why.** The review of #2487 found the doc and the refusal texts
out of date after the join started to bridge holes, and the join
silently made a retracing chain from an edge plus its chain. The
closed-ring case cannot reach the join from model picks today (the
stitch pass makes those runs a ring first), so the refusal is a guard
that names the case if that ever changes.

**Dropped.** Refusing an edge plus its chain (the result is clear, so a
refusal would only cost the user a re-pick). Treating a joined ring as a
ring (the routing that decides rings has already run when the join does).
A note on every hole of the tube (a hole on the material side is not a
wall the pass was asked to cut).

**Cost to change.** Small: the dedupe and the refusal are in one
function with unit pins; the note text is one function
(`machining2d::bridged_mouth_note`).
