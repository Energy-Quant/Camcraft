## #5605 - An include / exclude area boundary takes the closed chains and layers of a placed DXF profile

**What was decided.** `set_operation_area`'s `extra[].picks` accepts
`sketch_chain:` and `sketch_layer:` ids on a placed DXF profile, as
`set_operation_geometry` does. The boundary region is the one a 2D Pocket
on the same chains cuts (`area_sketch::resolve_region`): the raw placed
loops, with nested chains as islands and no tool offset. The command door
(`operation::boundary_sketch::gate`, called from `valid_boundary_src`)
refuses an open chain by its label, a chain that encloses no area, a model
pick mixed with profile picks, a profile of another setup, a 3+2 tilted
operation and a setup that turns its part (a part alignment); the
generator's `ring` refuses the last two again. The op stamp of a profile pick hashes the profile's placed
pose and its drawing (setup, join tolerance, layers, chain ids), so a
move of the profile stales the path.

**Why.** The issue asks for clamp zones drawn in a DXF to fence a Pocket
or a Face. Each refusal is the stricter reading of a case the region build
cannot read without guessing. Model-only boundaries go through the same
`source_problem` door, the same selection walk and the same stamp bytes as
before, so no existing path changes.

**Frame.** The region is read from the profile's placed world pose. A
moved profile in a work frame that is offset and turned against the world
lands right (pinned): the WCS moves only the posted numbers. A setup with
a part alignment turns its stock and parts into the setup frame while the
profile's own pose is not turned, so a sketch boundary there is refused by
name rather than guessed.

**Face.** Face clears the bounding band of its area and already refuses an
exclude inside that band by name (`face_band_sane`). A sketch exclude
follows the same rule: a clamp strip at an edge of the stock fences a
Face, and an interior clamp square is refused at generate ("use a
Pocket"). The pins use a strip for Face and an interior square for Pocket.

**Considered and dropped.**
- The open boundary (`area.open`) from a sketch chain: the issue asks only
  for include / exclude; it stays model-only.
- A model pick and a profile pick in the area picks of one operation: the
  profile law refuses the mix for a source; kept refused here.
- Reading the sketch region through the setup's part alignment: whether a
  profile should turn with the part is the profile placement law
  (#5441), not this issue; refused until that is settled.
- The schema note "model features only" (the issue's interim item 3):
  superseded, since the boundary now takes sketch picks.

**Cost to change later.** Allowing the mix or a sketch open boundary needs
the region build to read both kinds in one walk; the door and the stamp
already handle each pick on its own.
