## #7090 - The envelope gouge walk is bounded by 3-D boxes, not by a pair budget

**Decided.** The finish envelope's gouge scan (`sim/src/stock_sim/gouge_index.rs`)
keeps its XY lattice bins and its band walk. Each facet and each bin now
carries a 3-D box (a bin's box is the union of its facets' boxes). Before an
exact segment/facet distance, the walk compares the segment's box (grown by
an arc piece's bulge) with the bin's box, then with the facet's box. When
the gap is more than `r - best + eps`, the walk skips that bin or facet.
`eps` is `2e-8` of the largest coordinate of the scan, plus `1e-12`. A sliver
facet (normal under `1e-6` of its box side squared) gets an unbounded box
and is always measured. The budget counts work done: at most 60M exact
distances (the old limit) and 1,000M box tests. Over either, the scan
refuses by name, and the envelope law reports "NOT JUDGED" (#7036).

**Why.** A real part with about 262k facets and 38k moves needed about 125M
exact distances. The old scan refused it, so its post stayed held. A ball
that rides a surface stands exactly `r` from the facets under it and more
than `r` from all others, so almost every pair in its XY band can be ruled
out by a box. The walk order does not change, and a skipped facet cannot
have changed `best` (its computed distance is at least `r - best`). So the
answer (`gouge_mm` and its place) is the old scan's, bit for bit. The unit
tests compare the indexed walk with the unpruned walk and with every facet
against every segment on 240 seeded cases.

**Dropped.**
- A BVH over the facets: more code, and a different visiting order, which
  could change the reported place when two facets tie.
- A budget that scales with the machine: the time would still grow with all
  pairs, and the verdict would depend on the host.
- No margin (`eps = 0`): the face test of `dist_seg_tri` accepts a foot
  `1e-9` (barycentric) outside its facet, so a computed distance can stand
  under the true one; a pin shows a missed reading without the margin.
- Cancel and progress inside the scan: `camcraft-sim` has no dependency on
  `camcraft-motion`, where the cancel and progress scopes live. Verify runs
  on the generate worker thread, not the UI thread. A new dependency needs
  its own decision; the scan is now short enough without it (see the PR).

**Cost to change later.** Local to `gouge_index.rs`. The budget numbers are
only in `GougeBudget::SHIPPED`. Generator output and the cache stamp do not
change.
