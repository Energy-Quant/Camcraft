## #5890 - a plain click picks one face, a double-click the tangent faces

**Decided (owner, conforms to SolidCraft).** A plain face click picks the
single face under the cursor: a flat top beside fillets alone, or one
fillet / one cylinder wall as one curved face. A double-click picks the
tangent faces round it - the whole smooth band (flat, fillets, walls) as
one `Patch`, what a plain click took before. Alt keeps only its edge
meaning (the one segment). The Face mode shows a visible line: "Click: one
face - Double-click: tangent faces".

**How.** `feature::weld_keys` sets which faces stand alone: a planar face
whose width (2 x area / perimeter) is at least 4 x the median width of its
weld group is a flat of its own; the curved strips left are re-split by
connection. `face_patches` names those curved faces, `tangent_patches` the
bands; `patches` lists both, so every stored `Patch` id resolves as before.
A pure cylinder wall is both with one id. `WeldedFace` carries `sel` (plain)
and `tangent` (double); `tangent_selection` reads the second.

**Why the ratio.** The weld joins facets under 40 degrees, so geometry sees
a flat beside fillets and a rounded pocket's flat wall beside corner strips
as the same shape. Under the owner's rule both mean "one face per click",
so the one rule serves both; equal-strip walls (ratio near 1) stay one face.

**Dropped.** An Alt modifier (first version of this PR); a toolbar toggle;
lowering the 40 degree weld (changes every wall and chain).

**Behaviour change.** A plain click on a welded wall that held a flat now
takes the flat or one curved face; a saved band `Patch` id still resolves
(`patches` lists bands and single curved faces). A box select takes one item
per flat or curved face, and a Do-not-touch or avoid pick by plain click
protects one face, not the band. The tangent pick is mouse-only (a
double-click); there is no keyboard route yet, and MCP picks by explicit
face or patch id, so it needs no parameter.

**One undo step.** The first click of a double-click is a full pick. The
second runs `ReplaceOperationGeometry`: it undoes the pick step the first
click made (only while that step is still the newest) and then sets the
band, so one Undo returns to the state before the pair. The setup pickers
(plane, locate, axis, ...) take their face on the first click and ignore the
second, so their status line stays.

**No overlap in the list.** The command dedupes only exact repeats, so the
list rule is ours (`pick_overlap::fold`): adding a band takes the faces and
curved faces it holds out of the list; adding a face a listed band holds is
refused by name ("is already part of the picked tangent faces").

**Cost to change.** The ratio is one constant (`FLAT_WIDTH_RATIO`).
