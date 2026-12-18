## #7113 - 2D Adaptive: the Offset-rings fallback runs without chip thinning

**What was decided.** When an Adaptive pocket (2D Adaptive, or a 2D Pocket
with the Adaptive strategy) falls back to Offset rings, the rings cut at the
op feed times the radial chip-thinning factor of the op's optimal load
(`camcraft_tools::cutting::thinning_factor`), and one path note says it:
"adaptive: the op feed F mm/min holds chip thinning for an optimal load of
L% of D; the Offset rings cut up to the full tool width, so they run at
F' mm/min". The note has none of the fallback words that the kernel law
harness counts (`is_fallback`): it names a feed, not a second fallback.
The old planner goldens `kernel_adaptive_{auto,inside,outside}.cl` move
by their ring F words and this note only (no point moves). The change is in the motion crate's pocket emission
(`machining2d/ring_feed.rs`, called from `pocket_emit.rs` and, per level,
from `pocket_avoid.rs`). For the issue's pocket the rings now post
1223 mm/min (the table's full-width feed) in place of 1713 mm/min.

**Why.** `apply_cutting_data` divides fz by the factor for an Adaptive op
(the feed is valid only at the load), but the rings cut a narrow channel
almost as a slot. Multiplying by the same factor gives back the table's
unthinned feed and needs no stored state: the factor is recomputed from the
op's own `optimal_load`. Prime Directive: the safer output, and the note
names it.

**Considered and dropped.**
- A note or verify finding only, with the thinned feed kept: the posted
  feed stays 40% over the table's full-width value; the issue recommends the
  feed change when the factor is known, and it is.
- Storing the unthinned feed on the op: a project-format change for a value
  that the load already gives.
- Raising the feed of a hand-set Adaptive feed: never done; the factor is at
  most 1, so the rings only slow down. A user who set a full-width feed by
  hand gets a lower ring feed (conservative), and the note shows both.

**Not changed.** The 3D Adaptive ladder (Pocket3D / MultiAxisRough with the
Adaptive strategy) on its per-level ring fallback, and the Adaptive rest
rings, keep the op feed; they are other emitters.

**Cost to change later.** One function (`ring_feed`); removing the call
sites restores the old feed.
