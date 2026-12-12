## #2153 - An off-grid part keeps its conviction through the prior traverse re-read: pinned, no code change

**Decided:** close the issue with a unit test, not a code change. The new
test `off_grid_part_keeps_conviction_in_every_prior_traverse_mode`
(`crates/sim/src/verify/prior_traverse.rs`) puts a part wholly off the
prior stock grid, under an upright lateral rapid at the clearance plane,
and checks that `acquit_traverses_by_prior` keeps the `RapidInStock`
conviction in each mode that reaches the re-read (Area, Boundary, Engrave,
Carve, Cone, Envelope, Undercut). A control with no part clears the
warning in each mode, so the test sees the part test, not a mode guard.
The module doc now says why the condition holds.

**Why:** the issue's first option is "prove that condition for every mode
that reaches the re-read". The part test (`top_within` on the part's
facets) does not read the grid, so the grid's clamp cannot hide the part.
An earlier claim (2026-11-19) found the same with a temporary test that
was not committed and covered five of the seven modes; this file's test
covers all seven.

**Dropped:** the issue's second option, reading off-grid columns as
unknown. It would keep convictions of rapids that pass beside the stock
over plain air (for example the approach to a vise-held part), where the
column law and the part test already agree that the tool is clear. The
issue asks for it only if the condition cannot be proved.

**Cost to change later:** none. If a later change makes off-grid read as
unknown, this test still passes (the part case keeps the conviction); only
the empty-part control would need its assertion turned.
