## #7192 - the post gate states a gouge's reach into the part, not only its column height

**What was decided.** The column verdict is unchanged: the same columns
convict, `Deviation::max_gouge` keeps the column height, and the post gate
refuses exactly as before. A new measure, `stock_sim::overcut`, reads the
convicted columns after the verdict and gives the worst column's reach
into the part: the smallest radius around its centre at which a part top
lies at or below the column's cut (within the verdict tolerance), capped
by the column's own depth. The gate line now reads
`worst <reach> mm into the part at (...)`, and adds
`(a column cut <height> mm below the model top)` when the column height
is more than the reach. The op names and the stock-source hint follow
the point of the stated worst.

**Why.** A drill 0.02 mm over a through hole cuts a sliver of the hole
wall. The column verdict charges each column in the sliver the whole
plate height (11 mm), and "worst 11.02 mm" reads like a crash. On a
floor the reach equals the column depth, so a floor gouge reads as
before.

**Considered and dropped.**
- Change `max_gouge` itself to the reach: it is read by the carry merge,
  the edge-break credit, the incoming-stock report, the UI readout and
  many tests that pin the column law (`wall_slack`). A separate measure
  keeps every verdict and its pins as they are.
- Only rename the number ("column height"): the issue allows it, but a
  correctly labelled 11 mm still does not say how big the error is.
- An exact point-to-mesh normal distance: it needs an inside test per
  sample point and a sampling of the cut span; the lateral reach on the
  part top is exact at walls and floors and costs one bucket per ring
  sample.

**Cost to change later.** The ring reads 16 directions with radii growing
by a quarter, so the reach of a column can overstate by one step (25 %),
never understate. A finer step or more directions is a constant in
`stock_sim/overcut.rs`. The reach is read at column centres, as the
verdict itself is: a centre in the sliver reads its own depth into the
wall, which can be less than the cutter's full overcut by less than one
cell. The column verdict that blocks the post is not affected.
