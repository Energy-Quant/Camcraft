## #7147 - One work budget for the carried-stock hold check

**What was decided.** The hold check of carried setups
(`fixture_carried::carried_fixture_problems`, #321/#1530/#1580) now pays
its sub-pitch boundary scans (`carried_boundary_scan`, box and mesh paths)
from one shared `ScanWork` budget for the whole gate run:
`SCAN_WORK_BUDGET` = 100,000,000 history-cut reads. One unit is one cut of
the carried body's history read by one region classification or by one
point sample. Every region and every point pays before it reads. When the
budget cannot pay, the scan stops at once. Each fixture judged after that
point is a gate problem "could not be judged against the stock carried
from setup '...': the hold check spent its work budget (N of M history
reads, R regions)". This problem holds the post. The old entry points
(`boundary_box_penetration`, `boundary_mesh_penetration`,
`fixture_carried::mesh_penetration`) keep their signatures. With a spent
budget they return the box's whole reach (a hit), never "clear".

**Why.** The cause was observed with a stack sample, not guessed. A
synthetic two-setup job (a 30 mm cube with R3.125 fillets, 8 operations
and a 0.8 mm tool; setup 2 flipped onto a closed nest mesh) gave 40 of 40
samples in `MeshQuery::resolve -> Body::classify_region ->
History::spans_among`. Each region read every cut of the history (about
137,000 cuts), and each region got a fresh 50,000,000 budget. Nothing
capped the region count. The scan splits down to 2 micrometre leaves,
along every face where the fixture touches the carried stock. Verify did
not end within the bound of the run. Each setup alone has no carried
fixture check, so each setup alone verified in seconds.

The budget size is measured on that job (release build, about 137,000
history cuts). A built-in vise that holds the flipped part needs 34
million units (about 8 s) and is judged, as before. A first try at 20
million refused that vise as "could not judge", so it was raised. The
nest that touches the fillets spends about 1.3 million units a second,
so it stops after about 75 s. A program with few moves gets many more
regions for the same budget, so the existing hold tests still finish
with a verdict.

**Considered and dropped.**

- A wall-clock deadline: not repeatable. The same project could pass on
  one machine and be refused on another, and a test cannot pin it.
- A cap on the region count only: the cost of a region grows with the
  length of the program. A count cap would bound a short program well and
  a long program badly.
- A faster algorithm (a spatial index of the history cuts, so that one
  region reads only the cuts near it): this is the real cure. It changes
  `carry_boundary::classify_region` and the history reads, and it needs
  its own laws and tests. It is left for a follow-up issue. Until then a
  long program against a close-fitting nest gets "could not judge", which
  holds the post by name.
- Reporting a spent scan as the conservative "stands inside the stock
  (N mm deep)": this is a false statement about the fixture. The new
  problem says what is true: the check did not finish.

**Cost to change later.** The budget is one constant in
`crates/sim/src/stock_sim/carried_scan_work.rs`. A faster
`classify_region` lowers the cost of a unit and lets the same budget
judge more. The unit of work would then need a new measurement.
