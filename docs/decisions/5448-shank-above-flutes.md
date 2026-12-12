## #5448 - a shank no wider than its cutter is judged above the flutes

**What was decided**

- A new verify law, (c4), in `crates/sim/src/verify/kerf_reach.rs`, judges
  the upright shank and holder bands that law (c) skips because they are no
  wider than the cutter.
- It runs where law (c) runs, less the turned family (`Revolve`, and
  any path cut with a stated nose radius, the turning convention): a
  lathe's meridian has no column above a tip, and its own scans judge the
  cut.
- At each reach point of a cutting move, for each such band, a point q on
  the band's disc (its centre and two rings) convicts when q is in stock
  and the stock top there, before this move, stands above both:
  - the band's bottom (the tip height plus the band's `above`; on a
    leaning move, at its rim's lowest point, #1303's R·sin θ, so the
    reading carries on across the upright tolerance, #938, with no step);
    and
  - the height the flutes can clear it to: where q first came within the
    cutter's radius on this move, plus the flute length.
- The finding is a `ShankHit` (part false) and holds the post, as law (c)
  does for a wider band. Law (c)'s or (c3)'s own finding on a move comes
  first: one word per move.
- A plunge (upright, no travel in XY) is never convicted: its flutes meet
  the column at the start and clear it on the way down. Where the start
  itself stands under a column's top, the move that took the tool there is
  named: a rapid by the rapid law, a feed by this law. Read on the plunge
  it would be the stock's highest point over a hole whose own stock is
  lower (a spot drill on a floor under higher walls, or in a pocket an
  earlier operation cut), and no re-read looks at a cycle's first move.
- An arc is read along its own chords, each point at its own Z on the arc
  (`Move::segments3`). A helix is not level: read at its end's Z, as law
  (c) reads an arc's points, a rising helix out of a deep hole showed the
  band above the stock while its low start ran in stock. The flutes' reach
  is taken from where the tip came within the cutter's radius of q for the
  stay it is in. A column the arc left and came back to is read from its
  return, because the tool may have gone down more than the flute length
  in between. A level arc reads as before.
- A band whose bottom is at or above the raw stock top is skipped, as in
  law (c).
- The prior acquittal (#5381) runs the same law again, with the stock top
  read as the lower of this operation's own rest and the prior operations'
  carried column. A later operation in a slot an earlier one cut is
  acquitted.
- A column no move has cut is read at the stock's highest point, the part's
  included, as in the column law. Where the stock under the tool stands
  lower (a floor under walls that rise above the setup's stock, a stepped
  casting), a conviction is read again against the stock and part solids
  under the band (`kerf_stock_top.rs`), with the fail-closed rules of
  #1091's re-read of a dive and the bound of #2121's re-read of a
  traverse: each column's top is the lower of the rest and the highest
  the solids stand over it (a slope at its own height there, not at its
  far end), lifted by the model excess. It
  removes only this law's own word: a move the law does not name on its
  own rest, a hit on the part and a leaning move keep their verdict, and
  every band wider than the cutter must end above the solids too, because
  the one `ShankHit` of a move may be law (c)'s. On an arc those bands are
  asked at law (c)'s reading and at the arc's own heights.

**Why**

- Law (c) reads every band no wider than the cutter as standing "in the
  flutes' own kerf". The kerf is only the flute length tall.
- In the issue's repro, a D10 cutter with 15 of flute cuts an outside
  contour 25 deep in one level. Its D10 shank runs through 10 mm of solid
  stock for the whole loop. Verify said ok, with only #3525's advisory note.
- The rest model is a column model: a cut at height z clears the whole
  column over q, whatever the flute length. So the move's own cut cannot
  count as the shank's clearance; the entry height plus the flute length
  bounds it.

**Considered and dropped**

- Lift the kerf skip in law (c). That law samples boundary points against
  the column model, and it would then convict a same-diameter shank in
  every ordinary contour level, where the flutes did clear the column.
- Make #3525's note hold the post. It fires on depth alone, including
  levels the flutes reach, where nothing rubs.
- Put the law in (c3) `turn_cells`. Upright cells are law (c)'s.
- On an arc, the flutes' reach from each point's own height, with no first
  contact. It never reads too little. But an arc that goes down while its
  columns stay under the cutter, close to a plunge, would be named where
  nothing rubs: the reading the plunge rule was made to stop.
- On an arc, the first contact on the whole arc. A column beside both ends
  of a half-turn is under the cutter at the start, is left, and is met
  again lower down. Read from the start it stood clear, where the same arc
  written as straight chords is named.

**Cost to change later**

- One file, one call in `engine.rs`, the re-read in `prior.rs`, and the
  re-read against the solids (`kerf_stock_top.rs`, called from the app's
  `stock_top_law.rs` after verify in both frames).
  Removing the call turns the law off; no stored verdict depends on it.

### 2026-12-10 - a Stock source re-reads the stock it is

**What was decided**

- The re-read against the solids now has a stock for a Stock-sourced
  operation: the source itself, the stock (`stock_top_law::kerf_stock`),
  turned into the plane's frame on a tilted plane. Before, it had none (a
  Stock source has no separate judged stock), so it stood down and every
  conviction stood.
- The probe, on the A30 B20 2D Pocket of #5640's test (stock a box laid
  along the frame, its own top at local Z 10; D10, 22 mm of flute): law
  (c4) named moves 3-10 and 15-17, the level with the tip at local Z 10.
  The flutes end at Z 32 and the shank band runs from Z 32 up. The real
  stock under every one of those moves stands at Z 10, 22 mm under the
  band. Law (c4) read an uncut column at the plane's stock cap, the corner
  max of the stock's world box in the frame: Z 58.2. The hits were false.
- Pinned in `crates/app/tests/area_open/kerf_tilted_stock.rs`: the Stock
  pocket on A30 B20 has no shank hit (red before), and the same stock on
  3 mm of flute, cut 10 deep in one level, keeps its `ShankHit` on stock.

**Why**

- The cap over-reads a turned stock by design (an over-report, never a
  hide). The re-read against the solids exists to take that over-read
  back where the solids do not bear it out. A Stock source is the case
  where the solid is known best: it is the stock.
- The tap entry and the band around the parts already read a Stock
  source's facets as its stock (`generate.rs`).

**Considered and dropped**

- Read the cap from the turned stock's own facets in the plane's frame.
  That changes the cap of every law in the tilted arm (the rapid check's
  known world-box reading of #5640 included), beyond this issue.
- Change #5640's test to let the shank hits through. They were false, and
  a shank hit holds the post.
- A model source with no judged stock: unchanged. Its region stands in
  for the stock, and no solid bounds that reading.

**Cost to change later**

- One helper in `stock_top_law.rs` and its two calls in `generate.rs`.
