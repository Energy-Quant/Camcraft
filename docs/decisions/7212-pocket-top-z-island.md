## #7212 - 2D ladder entries beside a wall that stands above Top Z

**What was decided.** The carry check of the 2D ladders
(`top_stock::dives_into`, used through `carry_need!` at its 8 call sites
in `operation/generate.rs`, among them 2D Pocket and 2D Contour)
reads the prior stock over the tool's disc widened by half a cell
diagonal of the prior grid. The rapid law and the plunge law read the
column that holds each sample of the disc. Thus a wall or an island whose
first column centre is within half a cell diagonal of the disc convicts a
rapid down beside it. The carry check now sees the same dive. When it
does, the generator runs again with the entries lifted over that
material (the #1559 path): the entry starts over the wall top and feeds
down. The path carries the existing "Carried stock:" note.

**Why.** On the reported job the links already used the user's retract
plane (Z 22 in the pin), above the island. The findings came from the
vertical rapids down to the feed-start height (Top + plunge height) at
row ends, where the tool runs tangent to the island or to the pocket
wall. Those walls stand above Top. The verify rapid law convicted these
rapids, but the carry check read a disc that was half a cell narrower
and acquitted them. So no setting gave a clean path. Measured on the
pin: the check at the tool radius (6.0) said "no dive", at 6.5 "dive".

**Considered and dropped.**
- Lift the links to the island top by a new height rule in the motion
  planner. Dropped: the links already obey `retract_z` and the link
  modes (shown by a probe over zigzag and offset rings with all three
  link modes). The planner does not know the wall heights.
- Grow the carry reach of 2D Pocket from its region to a band around it
  (as Contour does with `contour_reach`). Dropped: the reach already
  read the wall top (Z 20); only the dive test was too narrow.
- Make the verify laws read a narrower disc. Dropped: a weaker check is
  not a fix (Prime Directive).

**What it costs.** An entry that stands within half a cell diagonal of
material above its feed-start height now feeds down from over that
material, where before it was a rapid (that verify convicted). Entries
with a clear gap keep their path byte for byte. The fed descent is
slower; it is the same cost as the reporter's workaround (Top at the
island top), without the extra air cut on every level.

**Not changed.** The plunge law still reads the wall cells beside a fed
descent and names a non-blocking `plunge_too_deep` on some of the
lifted entries (3 on the pin). The post is not held by it. This is a
reading of the verify law, filed as a follow-up.
