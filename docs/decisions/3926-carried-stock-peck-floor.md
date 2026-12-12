## #3926 - The peck floor of a tab window dive under carried stock

**What was decided:** Under carried stock, the floor with no cut that a
later 2D Contour tab window dive pecks from is the real stock top. The band
over a ring's first level is the larger of one stepdown and the carried
stock over the op's top (`entry_top - top_z`). Without carried stock the
band stays one stepdown, so nothing changes there.

**Why:** Under carried stock the levels start on the op's top itself, and
the material above it is real. The old band (one stepdown) put the floor
at Z 4 under a Z 6 stock top, so the first peck bit 4 mm. Now each window
pecks Z 4, Z 2, Z 0.

**Considered and dropped:** Keep the current floor and record it (the
issue allows this): dropped, because the tool load is the risk that the
peck exists for. Pass the shared first level to `uncut_floor` to read the
band exactly: dropped as a larger change; the `max` reads the same band
when the stock stands over the top, and a higher floor only adds air pecks
on a shelf ring, never a deeper bite.

**Not changed:** The ring start dive to the first level still does not
peck (#3678), and the verifier still names it.

**Cost to change:** One line in `contour_peck::uncut_floor` and the pin in
`crates/app/tests/plunge_depth_tab.rs`.
