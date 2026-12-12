## #5766 - A drill's hole-to-hole rapid at its R plane is re-read against the program ahead

**Decided.** An upright drill (no cross holes) re-reads a convicted lateral
rapid UNDER its clearance plane against the grid the earlier operations left
(`prior_traverse`, flag `under_plane`), the way a rapid at the plane already
was (#2121). The conviction stays unless every prior column under the tool's
capsule stands at or under the rapid's low end and the part stands under it
too. Drill caches take a scoped stamp salt (`drill-r-plane-prior-5766`), so
only drill caches read Stale once.

**Why.** The column law reads the op's own cuts and the raw stock top, so a
Face ahead was invisible to a rapid at R under the raw top; the post was
held for a path through air. The prior grid bounds the stock from above (the
op's own cuts only lower it), so an acquittal read there cannot pass a rapid
through standing stock. Raw stock, a Face that stops above R, an R under the
faced top, and a part reaching over the rapid still hold it.

**Dropped.** Re-reading under-plane rapids for every kind (wider than the
issue; #2121's test pins the old conviction for them). Reading the faced
height instead of the grid (the grid also sees a Face that left stock at the
holes' XY).

**Cost to change.** One flag and one salt; remove both to go back.
