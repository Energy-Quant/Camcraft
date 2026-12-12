## #3555 - Drilling on a mill: the radial-hole skip wording, the material.rs split and the docs row

**What was decided.**

- The `skipped` sentence for a radial hole on a mill now reads "the D mm
  radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is
  a mill with no turret - drill it in a setup that faces it". The two
  wrong parts are gone: "reaches it only from the side" (false for a hole
  along -Z, the #3448 case) and "type it into a hole list by hand" (on a
  mill the only list is the Z list, so that drills a Z hole at the place
  of the radial hole). The sentence is built in one function,
  `cross_reach::skip_sentence`, pinned by a unit test.
- `material.rs` (427 lines) is split along the Detect holes seam:
  `holes_of`, `bosses_of`, `cross_holes_of` and `detect_holes` move as
  they are to the new `operation/material_holes.rs`, re-exported from
  `material`. `material.rs` keeps the material read, the section and
  stadium builders and the height refusals (328 lines).
- The `detect_holes` MCP description gets one sentence: a Drill operation
  on a mill stores no radial hole and names each one in `skipped`. The
  reference doc is regenerated from the tool table.
- Generate with a `cross` list on a plasma, waterjet, laser or EDM machine
  is not changed here. It is filed as its own defect (#6094).

**Why.** The issue asks for the correct advice only, a split along the
domain seam with no behaviour change, and a doc row that tells the truth.
Detect holes is the one part of `material.rs` that is a feature of its
own (it reads the material, it does not build it), so it is the clean
seam.

**Considered and dropped.** Splitting off the section and stadium
builders instead: they are shared by many generators, and a move there
touches more call sites. Fixing the Generate gap in this PR: it is a
refusal law on the generation path (safety floor, `effort:high`), out of
the scope of a `medium` issue.

**Cost to change later.** Low: one sentence, one module boundary, one
doc row.
