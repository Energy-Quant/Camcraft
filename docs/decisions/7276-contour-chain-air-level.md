## #7276 - 2D Contour on chains reads the stock the program ahead left

**What was decided.** The three 2D Contour arms that #7205 left on the
declared stock top now lower the stock top of their level law to the
stock that the program ahead left over their reach
(`top_stock::remaining`):

- the sketch-contour arm (closed and open sketch chains);
- the open-boundary arm (the tool-centre run of the open pass);
- the Selection arm when it has open runs, alone or with rings.

The reach of a chain is new: `top_stock::chains_reach` sweeps each chain
with a disc of one tool diameter plus the radial stock to leave
(`Region::sweep`), on both sides of the chain, and a closed chain is
walked back to its start. Both sides are read because a sided chain's
side is only known inside its generator; the wider reach can only read a
higher stock top (one more level), never a lower one. With rings and runs
together, the rings' reach (#7205's band) and the runs' reach are read
and the higher of the two stands.

**Why.** The level law (`cut_levels_under`) already drops the Top Z level
when no stock stands over Top Z. These arms handed it the raw setup stock
top, so after a Face had cleared the top the level at Top Z stayed, cut
air and took the lead-in.

**Asked only where it matters.** These arms read the program ahead only
when the raw stock top stands over Top Z. Otherwise the ladder has no
level at Top Z already, and no simulation of the program ahead is run.

**Dropped.**
- A note when the prior cannot be read. Such an arm keeps the declared
  top and the old ladder, as every arm does since #5641 and #7205 (stated
  in `docs/decisions/7205-contour-air-level.md`). The existing "Top below
  stock" and "Carried stock" notes still report stock over Top Z. A new
  note would show on every program with a tilted frame or a modelled
  stock, where it tells the user nothing to do.
- Including the leads in the reach. #7205 left them out for picked rings
  too. A lead feeds at the level; the entry and dive laws judge it as
  before, and no check is loosened.
- Reading only the chosen side of a sided chain. That needs the side
  resolution of the generators in `motion`; the both-sides reach is
  conservative.

**Not covered.** A tilted frame or a stock without an analytic prior
keeps the declared top: unknown removal never counts as air.

**Cost to change later.** `chains_reach` in
`crates/app/src/operation/top_stock.rs` and three `if`s in the Contour arm
of `crates/app/src/operation/generate.rs`; the pins are in
`crates/app/tests/operations/contour_chain_air_level.rs`.
