## #5967 - Stock view subdivision decided per edge

**What was decided.** `field_view::subdivide` (crates/sim) splits an edge
only when that edge is longer than the limit, judged from its two ends
alone, at a midpoint that is bit-identical for either direction. A facet
with one, two or three long edges becomes two, three or four facets of the
parent's winding, and the children are judged again from a worklist (no
recursion). Facets with no long edge pass whole.

- Limit: `max(EDGE_CELLS * cell, longest / 2^MAX_ROUNDS)`, so the old
  bound (32 cells) and the old cap (no split below the model's longest
  edge over 64) both hold.
- Two long edges: the corner at the shared vertex is cut off, and the
  remaining quad is cut along its shorter diagonal (tie: from the first
  vertex). The new diagonal is inside the facet, so either cut keeps the
  shell closed; the shorter one keeps the children fatter and ends the
  refinement sooner.
- A cell that is not a positive finite number, or an edge whose length is
  not finite, refines nothing (as the old code did through its zero
  rounds).
- A run past an output budget of 4^(MAX_ROUNDS+1) facets per input facet
  returns the input unchanged with a warning, never a half-split (open)
  shell. Uniform rounds made at most 4^MAX_ROUNDS a facet; the per-edge
  split stays near that for the worst facet and far under it for the rest.

**Why.** The old code took its number of rounds from the one longest edge
and split every facet that many times, so a large part with one long edge
went to gigabytes (the issue's 1.64 GB allocation). The field's parity law
(`validate_shell`) needs a closed shell; a decision made per edge, from the
edge alone, keeps every shared edge split the same way from both sides.

**Considered and dropped.** Per-facet round counts (a facet split 4-way as
often as its own longest edge needs): neighbours with different counts
split their shared edge differently and open the shell. Recursion: a
worklist is bounded and cannot overflow the stack.

**Cost to change later.** Local to `subdivide` and its two helpers; the
pinning tests in `crates/app/tests/stock_view.rs` check the shell, the
edge bound, the area and that small facets pass whole.
