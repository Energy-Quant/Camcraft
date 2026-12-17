## #7218 - a tap's run-out below the stock's bottom face is air

**Decided:** the bore law that a tap and a counterbore's pilot share
(`operation::bore_ahead::open_to`) reads a hole as open when the stock the
program ahead leaves stands, over the whole bore, at or below the stock's
lowest point. Below the stock there is only air, as #5622 already reads a
gap that the stock carries. The stock's lowest point is the lowest vertex
of all its facets, not of the facets under the bore alone.

**Why:** the prior grid is a height field: a column cut to z -2.642 reads
as solid from below up to -2.642, also where that is under the stock. The
tap was refused unless the drill ran past the tap's own run-out, in air
under the part, toward the parallels or the fixture plate. The global
lowest point can only read lower than the stock bottom under the bore, so
it never calls a hole open too soon; a stock that is lower elsewhere only
keeps the old, stricter refusal.

**Dropped:** clamping the prior grid's column heights to the stock bottom
inside the sim crate (wider change, touches each reader of the grid); a
per-bore bottom read from the facets under the disk (needs a lowest-over-
disk facet reader that the code does not have, for no gain on the reported
case). The thread mill's law (`thread_entry::judge`) does not take the
stock's facets and is not changed here.

**Cost to change later:** one function in `bore_ahead.rs`; the pins are in
`crates/app/tests/drill_prior/tap_entry.rs`.
