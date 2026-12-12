## #4324 - Path kernel: the order stage starts a ring with two near vertices

**What was decided.** The fig8 pocket with Pass start Inside was refused
because a ring holds two vertices within `KERNEL_TOL`. A reversal that
keeps the first vertex as the start, or a restart at the second of the two,
put a vertex at the end that is the start point again. `Curve::checked`
refuses that as `REPEATED_START`, and the order stage hid the reason
behind `NOT_REVERSIBLE`.

- The order stage now restarts and reverses a closed curve through one
  helper, `closed_from` (`crates/pathkernel/src/order/stage.rs`). When the
  constructor refuses a start with `REPEATED_START`, the start moves back
  to the vertex before. It moves only while that vertex is within
  `KERNEL_TOL` of the asked start, so the start point is the same point by
  the kernel's measure. No fallback record is written: the asked start is
  kept within the tolerance.
- In the walk, a tried start vertex that no constructor accepts leaves the
  list of tries. The curve is refused only when no tried vertex can start
  it.
- `NOT_REVERSIBLE` now names the constructor's reason as a refused try
  (`Refusal::after`), so the inner reason is visible.

**Why.** The near pair is valid geometry from the guide stage (an exact
arc cut in short chords). A start that moves by less than the tolerance
changes no cut. The rule stays in the order stage, as the brief asks.

**Port to main.** The fix was first merged into the retired
`side/path-kernel` (PR #4624) and never reached `main`. Under **Path
kernel on main** it is ported to `main` as is: the order stage of `main`
had the same `rebuilt`, `reversed`, `restarted` and `starts` code that
#4624 changed. One change from #4624: the tries in `starts` are
gathered by a plain loop that keeps the first refusal (no `partition` and
no default refusal), and an empty list of tries stays an empty result as
before. The app pin of #4624 on the fig8 pocket
(`pocket_pass_start/kernel_route.rs`) is not ported: that suite does not
exist on `main`. The kernel law test
`order_link::a_ring_with_two_vertices_within_the_tolerance_is_restarted_and_reversed`
pins the fix. The unit test
`order::stage::tests::closed_from_moves_the_start_back_only_within_the_tolerance`
pins the bound: three vertices 0.6 `KERNEL_TOL` apart, a start asked at
the third is refused (`NOT_REVERSIBLE` after `REPEATED_START`) and never
moves to the first, 1.2 `KERNEL_TOL` away (review of #5937).

**A dropped start vertex keeps no note (review nit on #5937).** When one
tried start vertex is refused and another one starts the curve, the
refusal of the first is discarded. It is not made a `Note`: the start
vertex is the planner's own pick among the nearest vertices, not a choice
of the user, so nothing the user asked is changed and a note would only
repeat a search detail on each step of the walk (`starts` runs for each
ready curve at each step, so it would need a dedup path through `walk`).
The crate has no logging to take a debug line. When no tried vertex can
start the curve, the first refusal is still returned by name.

**Sync into `side/path-kernel` (#5332, maintainer's decision of
2026-12-08).** The fix reached the side branch twice: as #4624 and, with
the sync of `main`, as the port above. The sync keeps the side version of
`starts()`: it returns `(bool, Curve)` pairs for the heavy-end second try
and gathers the tries with `partition`. `closed_from` is the same on both
sides and is kept once.

**Dropped.**
- Merge or drop the near vertex: that changes the points of the curve, and
  law 3 (`Curve::same_cut`) refuses any change of the points.
- A fix in the guide stage (no near pair in a ring): a larger change in
  another stage, and the guide's canonical rotation can make the same pair
  at the closure. It can come later; the order rule then does nothing.
- A named fallback to a far start: not needed for the fig8 case. A start
  that moves farther than the tolerance is still refused by name.
- Porting the fig8 app pin with a new suite: a new heavy app suite is a
  larger change than this stage fix, and its old planner comparison
  belongs to the switch work.

**Cost to change later.** Small: one helper in the order stage.
