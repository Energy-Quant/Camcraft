## #1511 - a nest cut into a soft jaw (part 3, first slice)

**Decided.**
- A soft jaw may carry a nest: `JawSpec.nest`, a pocket cut down from the
  jaw's top. Its shape is in the jaw's own frame (x along the jaw, centred;
  y from the clamping face into the jaw; z up from the underside): a circle
  (`diameter` about `centre`), or outline loops. A radial `clearance`
  (default 0) grows it; `depth` runs from the top, at most the height. An
  old project has no `nest` key and reads back as a plain block.
- The nest is cut into the jaw's mesh, not judged beside it. Every law that
  reads a fixture's mesh (the sampled interpenetration check, the carried
  workholding law, the simulation's fixture hits) then reads the nest as
  empty space with no change to any law. Below the floor the jaw is one
  box; from the floor up it is the jaw's outline less the nest (`geo2d`
  booleans, the clipper2 bridge), triangulated by `Region::triangles` and
  extruded. The two closed shells touch at the floor, as the other
  accessories' shells do.
- A circle is drawn with its corners on the circle and its flats at most
  `NEST_SAG` (5 microns) inside it, with as many sides as that takes
  (16 to 4096): never less steel than the real jaw, as every accessory
  mesh (`accessory::mesh`). A part of that diameter meets the wall within
  the carried law's 10 micron contact tolerance and under the 50 micron
  interpenetration depth, so it touches the wall and is not a hit. A
  polygon drawn outside the circle was dropped: it would model up to 5
  microns less steel than the jaw for the tool's fixture hits.
- No project version step. A project with a nest opened in an older build
  keeps the saved, pocketed mesh; an edit there regenerates a plain block,
  which only adds steel.
- `from_part` (MCP and script) reads a part's outline where the jaw stands:
  the section at the nest floor with the shadow of every down-facing face
  between the floor and the jaw top (`slice::material_above`,
  `slice::shadow_above`). It is the projection of all the part's material
  in that band. The outline is stored on the jaw, not linked to the part: a
  cut jaw does not change when the part moves.
- Refused by name: a nest that misses the jaw (a centre in the wrong frame)
  or that leaves no jaw top, a depth past the height, a negative
  clearance, a self-crossing outline, more than 10,000 outline points.

**Why.** A round part, or a second side with no flat land, cannot be held
in plain jaws. The shop bores soft jaws to the part. Before this, that took
an external CAD model of the nested jaw imported as a fixture (#1530 judges
such a mesh). This is the smallest step that makes the built-in soft jaw
that fixture.

**Dropped.** Judging the nest as a void beside a plain block in each law:
three laws to change instead of one mesh. A section at one height for
`from_part`: it misses a lip or an undercut inside the band. A nest linked
live to the part: a cut jaw is a physical thing.

**Still open on #1511.** The jaw-cutting setup (the jaw pair as stock, the
pocket refusing corners tighter than the tool), the bolt holes and their
check against the nest, and a UI to enter the nest.

**Cost to change later.** The nest is one optional key on the soft jaw. A
new shape is one more `NestShape` variant.
