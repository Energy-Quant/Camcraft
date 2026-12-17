## #7134 - V-Carve on a whole DXF / outline-text profile

**What was decided.** A V-Carve whose source is one whole placed DXF profile
(outline text included) generates. Its region is built by the region builder
that 2D Pocket, Adaptive and Offset already use on profile chains
(`area_sketch::closed_region`, #1867): each closed chain is a piece, chains
nested in a chain of the same profile are islands by even/odd depth (the
counter of an "O"), and the existing V-Carve kernel carves that region. No new
geometry algorithm. Refused by name: an open chain, a chain with no area, two
chains that overlap in part, rejected drawing geometry, a tilt, a profile that
is not on a horizontal stock face, a Top under the profile, and a Bottom under
the stock bottom.

**Why.** Text is the usual V-carve input, and the region path already exists
and is pinned for pockets. On a profile there is no solid for the mark law to
judge the carve against (a Top typed under the surface was not convicted in a
first run of the pin), so the two unsafe height cases are refused before a
path instead of trusted to the verifier.

**Dropped.** Picked chains or layers of a profile for V-Carve: V-Carve takes
no picks at all yet (`PICK_OWED`), and the refusal "picked chains of a profile
are not supported yet" stays and is pinned. A new medial-axis builder for raw
chains: not needed, the kernel takes a region. Refusing a Top above the
profile: it carves narrower letters, not a gouge, so it stays the user's
choice.

**Cost to change later.** Picked chains: add V-Carve to the selection branch
of `area_sketch` and to the pick capability table; the region builder is
shared. The Bottom refusal is conservative (it does not subtract the cone
height); a finer check needs the tool in the region door.
