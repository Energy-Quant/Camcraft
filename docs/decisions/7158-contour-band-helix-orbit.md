## #7158 - a later finish band's helix keeps off the earlier bands' feeds

**What was decided.** The fix is in the generator, not in the verifier. An
inside 2D Contour with a helix entry and the finish sequence emits each
radial band (rough, finishing, spring) as a fresh contour. Each band put its
helix where its own room had space, and it did not see the moves of the
bands cut before it. On a small hexagon pocket the finishing and spring
bands found no room for an orbit at their lead start. They fell back to the
widest room of their own region. That circle was a fraction of a millimetre
off the rough band's orbit, over the same depth range, so the two helices
crossed in XY at a shared depth. The verifier's crossing law held the post
correctly.

Each band now gets the moves of the bands before it (`PreparedBand::prior`,
passed through `Engage::prior`). `contour_bore::helix_onto` takes the first
site in this order: the sites at the lead start and along the pass (as
before), then an orbit of an earlier band of the same radius whose disc
still fits the band's room, then the widest room (as before). It skips a
site whose helix crosses a feed of an earlier band (`contour_bore::orbit_crosses`).
Where every site crosses, it takes the first one as before, and the
verifier names the crossing. A band with no earlier band (the first band,
and every contour without the finish sequence) keeps its old placement
exactly.

**Why.** An earlier band's orbit flown again on the same circle, in the
same sense, coincides with that helix in XY. It crosses none of its chords,
and it descends through the column that band already cut down to each
level. That is the safe "do not retrace a different circle through cleared
stock" choice. The issue's other option, a verifier that does not count a
re-entry descent in cleared stock, would weaken a blocks-post law with a
material model that the crossing check does not have. The Prime Directive
rules that out without a proof that the motion is safe.

**One site for each band.** The crossing filter judges a site over the full
depth of the band, from the plunge height over the material down to the
bottom, and not over the depth of one level. Thus each level of a band
takes the same site. The entry depends on this: a lower level starts its
helix at the plunge height over the plane above, and only the orbit of the
level above opened that column. The core inside the ring still stands to
the top of the cut. The first version of this fix judged each level by its
own depth. A review found 10 of 2959 random contours where a lower level
went to a different site, cut the standing core, and `verify` did not name
it. With this rule the same 2959 contours have no such entry.

The filter is stricter than the crossing law: it holds each chord of the
orbit over the full depth, not over the turn that cuts it. A site that it
refuses without need costs a different site, not a bad path. On the same
contours 1811 pass `verify`, against 1814 with the first version and 774
before the fix.

**What the reproduction showed.** The issue suspected #6138 (the
lower-level start at the plunge height). On the synthetic hexagon the
crossings are also between the first-level helices of different bands,
which #6138 did not change. The cause is the band-blind helix placement,
not the start plane. The conventional cut reproduces it. The climb cut
did not cross on this shape.

**Dropped.**
- A site for each level, with a start over the top where the column is not
  open: it needs the record of each opened column, and it cuts air down
  through a second column on each band.
- A verifier exemption for descents in cleared stock: it weakens a safety
  law, see above.
- A stand-in plunge for a later band's entry: it loses the helix entry that
  the user chose, while the earlier orbit is legal.

**Cost to change later.** Small. The candidate order and the crossing
filter live in `helix_onto`. `prior` is empty everywhere except
`contour_finish::rings_and_runs`.
