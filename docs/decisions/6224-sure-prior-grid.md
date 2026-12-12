## #6224 - Verify's traverse law reads a "sure" prior grid

**Decided:** The traverse re-read of #2121 (`clearance_stock::acquit` into `acquit_traverses_by_prior`) no longer reads the centre-sampled prior grid. It reads a second grid of the same plan, the sure grid (`PriorPlan::simulate_sure`, `PriorCell::sure`). The sure grid cuts each operation ahead as a flat disc. The disc radius is the tool radius less `cell * (sqrt(2)/2 + 1/4)`. The disc rides the height of the tool's profile at its rim: 0 for a flat end or a drill flute, the radius for a ball, the corner for a bull nose, `radius * cot` for a cone (`stock_sim::sure_op`). Each point of a cell is within half a cell diagonal of its centre, and the column engine flattens arcs within a quarter cell. So a column of the sure grid is never under the stock at any point of its cell. The pad of one cell diagonal in `prior_clear` stays as it is.

**Why:** The grid stores one height per cell, read at the centre. A cutter lowers the whole column when it covers the centre. The 0.36 mm ridge of #5873 stands between two lowered centres of a 0.375 mm grid, and a 90-degree corner turned 45 degrees to the grid stands inside lowered cells (the second review of #5893). No pad sees what no centre holds. The sure grid turns the error into the safe direction: it keeps stock that may stand, and it never reads stock as gone.

**Considered and dropped:**
- A coverage bit or an upper-bound height in `Dexel` itself. Every writer of the grid would have to keep it true: eight cutter atoms, `set`, `fill`, `shift_tiles`, the carry and the exact history read. One writer that forgets makes it unsafe. The sure grid reuses the existing engine unchanged.
- Lowering only fully covered cells in `cut_chord`. That changes the stock model for rest machining and the display, not only the verify read.
- The exact profile of each tool, shifted by half a cell diagonal. That needs a change in each cutter atom. The flat disc at the rim height is a simpler upper bound. It keeps more stock under a ball or a bull nose, so fewer rapids close to those floors are acquitted.

**Costs, and what stays open:**
- A carried plan (one that crosses setups) has no sure grid: its body is read on a turned lattice, where the centres bound nothing. Its traverse convictions now stand.
- A tool with a radius under `cell * 0.96` cuts nothing in the sure grid.
- An acquitted rapid now needs about 0.36 mm more clearance from a wall, at a 0.375 mm cell.
- The sure grid is a second simulation of the plan. It runs only when a traverse conviction is left to re-read.
- The dive, plunge and undercut re-reads (`acquit_by_prior`, `acquit_plunge_by_prior`, `acquit_undercut_by_prior`) still read the centre grid. They are a follow-up issue.

**Cost to change later:** A tighter bound (the exact eroded profile of each tool) changes `stock_sim::sure_op` only. Moving the other prior re-reads to the sure grid changes their call in `generate.rs` from `PriorCell::get` to `PriorCell::sure`.
