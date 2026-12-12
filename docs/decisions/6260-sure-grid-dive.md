## #6260 - Verify's dive, plunge and undercut re-reads read the sure prior grid, and the sure grid proves a flush cut

**Decided:**
- The re-reads of a convicted dive (`acquit_by_prior`), feed plunge (`acquit_plunge_by_prior`) and undercut (`acquit_undercut_by_prior`) read the sure grid of the program ahead (`PriorCell::sure`, #6224), not the centre-sampled grid (`PriorCell::get`). The two call blocks move out of `generate.rs` into `operation/prior_reread.rs` (`acquit_dives`, `acquit_undercut`), so that a unit test reads the same grid choice that generation makes. Without a sure grid, the convictions stand. The undercut re-read now cuts the prior only when an undercut law convicted, as the dive re-read already did.
- The sure grid is cut by a new law (`stock_sim::simulate_sure`), in place of the isotropic shrink of #6224 (`sure_op`, removed; this part of `docs/decisions/6224-sure-prior-grid.md` is superseded). A column is lowered only when the four corners of its cell are inside the swept footprint of one move's flat disc, to the highest of the heights that the disc reaches at those corners. The swept footprint of a straight move is a convex capsule, so the whole cell is inside it. The lowest height that the disc reaches at a point is a convex function over the cell (Z is linear along the move, and the entry and exit parameters of the disc are convex and concave in the point), so its maximum is at a corner. An XY arc is cut as chords within `cell / 8` of the arc, each chord's disc shrunk by that deviation. A vertical-plane arc cuts nothing.
- Each tool is read as one or two flat discs, each lifted by the tool's profile at its radius: a flat end as itself; a bull nose as its flat bottom at the tip plus its full disc lifted by the corner; a ball as a disc of 0.6 of its radius lifted 0.2 of the radius plus its full disc lifted by the radius; a cone as a disc of half its radius plus its full disc, each lifted by `radius * cot`.
- A corner at exactly the tool radius counts as reached, with a slack of 1e-9 mm, so that a cut flush with a cell edge is proved.

**Why:** A ridge 0.36 mm wide stands between two lowered centres of a 0.375 mm grid. The centre grid reads it as cut, so a dive, a plunge or an undercut head into it was acquitted in silence (Prime Directive). The isotropic shrink of #6224 was safe, but it could not prove a cut flush with a cell edge: the shipped first-part example (Face1 flush to the stock edge, then Pocket1's dive next to it) and two more programs were refused. The corner test is exact for a cell inside one move's footprint, so a flush face, a 0.3 mm skin and a faced top all read as cut, and the ridge of #6224 still stands.

**Considered and dropped:**
- A test only at `camcraft-sim` level, with the two grids passed to the sim functions. It shows the gap, but it cannot see which grid `generate.rs` passes: a revert of the call to `get` would stay green.
- Falling back to the centre grid when no sure grid exists (a carried plan, a held stock that is not on the column engine). That brings back the gap for exactly those plans.
- Keeping the isotropic shrink and widening it only at the stock edge. The same flush cut happens inside the stock (two passes that meet on a cell edge), so it would only move the refusal.
- The exact profile of a ball or a bull nose at each corner. The lowest height over a cell is then not convex in general, so the corner proof does not hold. Two discs per tool are a simple upper bound.
- Switching `verify_bodies_with_prior` (the joined-bodies read, `generate.rs`) too. The issue does not name it, and it reads the prior for a different law. It stays on the centre grid.

**Costs:**
- A carried plan (one that crosses setups) still has no sure grid. Its dive, plunge and undercut convictions now stand, where the centre grid acquitted some of them. A sure grid for it needs a sure carry through each turn of the body, and is left to the maintainer (ASK on the PR).
- A cell that only two moves cover together (no single move covers all four corners) keeps its stock in the sure grid, so a dive into a floor cut by passes narrower than one cell stands.
- The sure cut runs each move once for each disc of its tool (twice for a ball, a bull nose or a cone), and only when a conviction is left to re-read.

**Cost to change later:** A tighter sure grid changes `stock_sim::sure` only. The grid choice of these re-reads is in one module, `operation/prior_reread.rs`.
