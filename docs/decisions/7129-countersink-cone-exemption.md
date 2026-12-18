## #7129 - a countersink plunge inside the modelled cone is exempted from the bore loop's wall reading

**Decided:** law (b) (`sim::verify::section::tangency`) gains one
exemption, in a new submodule `section::cone`. A Drill op now feeds the
verify the cone its holes declare - `VerifyContext::cone_holes`, one
`(centre, mouth radius, floor Z)` per usable, unstepped hole of a Z
drill with no cross (`material_source::cone_holes_of`, gated on the same
`DepthLaw::Contain` as the rims). While a move reads at its cone radius
(`Radius::cone_read`, the axial cone relaxation of #3020/#3451), a
declared hole exempts every region loop that (1) is not a declared rim,
(2) lies wholly inside `mouth + gouge_tol` of the move's axis, and
(3) sits behind a mouth the region really draws (`excess::traces`, the
same reading `is_rim` uses, now `pub(super)`). An exempt loop's floor
reads `0.0` for that move, so neither `region_gouged` nor `wall_gouge`
can convict it; the rim, the outline and every loop outside the mouth
judge exactly as before. The gates, all required: cone reading active;
move axis on the declared hole's centre to `RIM_MATCH`; tip no deeper
than the declared floor within `z_tol`; cone radius at the wall top no
wider than `mouth + gouge_tol`; mouth traced by a region loop.

**Why:** the issue's countersink op plunges an 82 deg cone tool to the
modelled countersink apex. Its cone at the top face (r = 3.8) is wider
than the plain bore under the countersink (r = 2.5), and law (b) judged
the move against the recognized bore loop - a wall the finished cone
passes behind by design. Stock simulation showed `gouge.cells: 0`: the
material the "gouge" names is exactly the cone the operation exists to
cut. The exemption's soundness is linearity: the tool's cone radius
grows linearly from its tip and the cone the declaration implies (mouth
at the wall top, apex at the floor) is linear over the same span, so
their difference is bounded by its ends - `r - mouth <= gouge_tol` at
the top and `0` at the floor against a tip no deeper than the floor -
and the tool cuts inside the implied cone throughout. The traced-mouth
gate rejects a fictional declaration (a wide mouth the region does not
draw exempts nothing); the rim exclusion keeps #1057's untightened rim
reading untouched; the tip gate keeps a shallower tool whose tip stands
below the declared floor convicted, because its cone would cut the
countersink surface itself. A move 0.1 mm deeper reads r = 3.887 >
mouth + tol and stays convicted - the pin proves the exemption is a
band, not a hole.

**Dropped:** carrying the exemption data on the `Cycle` (it has no
radius or floor field, and the declaration is op-level, not cycle-level);
exempting rim loops too (the mouth loop keeps its #1057 reading - its
sagitta margin at the issue's 64-segment mouth is 0.0051 mm inside the
untightened tolerance, so it passes clean without the exemption); a
looser axis tolerance than `RIM_MATCH` (a near-but-not-this hole's mouth
must not exempt); feeding `cone_holes` in the tilted plane's context
from world records without its gates (the gates stay shut on their own
there - a tilted move carries a stamped axis, so the cone reading is
off, and local-vs-world centres fail the axis and trace gates).

**Cost to change later:** the exemption is one function
(`section::cone::exempt`) plus one inert context field; removing it
restores the old reading byte for byte. Widening it (a stepped hole, a
model-driven countersink) needs its own soundness argument for the
wider gate set.
**Review fixes (2026-12-16):** the counted review at 2f1234c4 was clean
(0 BLOCKER, 2 SHOULD-FIX, 1 NIT), and its mutations showed each depth
gate of the exemption survives its own deletion, and so does the
wholly-inside clause. Chosen: fix on this branch rather than merge as-is -
each gate now has its own unit test (a 100 deg cone at the floor: the
radius gate alone; an 80 deg cone below the floor: the depth gate alone),
a counter-test pins that a loop outside the mouth stays judged while the
bore behind the cone is exempt, and the `floor_of` closure moved into
`cone.rs` (the 400-line law). Dropped: a counter-test for an island
wholly inside the mouth - such a loop stands behind the finished cone by
design and is soundly exempt (the tool's cone stays inside the declared
cone, so it cannot touch material behind the finished surface), and a
loop straddling the mouth circle would cross the rim loop, which the
region fuses. `floor_of`'s membership tests are now both identity
(`std::ptr::eq`), the rim check's own semantics; no reachable behaviour
changes.
