## #5176 - A viewport Measure tool, and the MCP tool `measure`

**Decided.** The Display menu has a "Measure features" entry, beside
"Look at a face". It arms a
pick collector: clicks on a face, an edge or a point of a part, a fixture
(vise jaws included) or the stock are read, and the result shows in a
floating panel over the view. One pick reads its feature. Two picks also
give dX, dY, dZ, the straight distance and, for two parallel flat faces,
the plane-to-plane gap. The MCP tool `measure` gives the same readings and
the same text lines. Read only: no command, no History step, nothing saved.

**Frames.**
- "WCS" (the default) maps through the inverse of the active setup's WCS
  entity, the one that the post writes from. With no work offset placed,
  the WCS readings equal world, and the panel and the MCP answer say so in
  words ("no work offset is placed - WCS readings equal world"). The
  numbers are still true in world, so this is a note and not a refusal.
- "World" is the frame the viewport draws and picks in
  (`setup_align::view_pose`, the active setup's table frame). It equals
  `list_features`' world for fixtures, the stock, and a part while the
  setup holds no part alignment (a test pins this). With a part alignment,
  a part's reading includes it and `list_features`' does not: a part-to-jaw
  distance is only true in the frame where both are placed. The answer says
  so (`part_aligned`, a note).

**Tolerance wording.** A recorded chord (reduced STEP import) is shown as
"+/- c". A STEP model with no chord record that Camcraft meshed itself is
shown with the importer's cap (`step::CHORD_CAP`). An STL, an OBJ, a mesh
made in code, a SolidCraft model, a built-in fixture or a box stock has no
record, so no tolerance is claimed: "reads the mesh as given (tolerance not
stated)". An unknown-fidelity body says "fidelity not known". A pair takes
the weaker of its two picks.

**Cylinder or not.** A curved patch reads as a wall (with a diameter) only
when `cylinder::axis_through` accepts it and a least-squares circle (Kasa)
fits its vertices within the circle pick's own tolerance,
max(`ARC_ABS_TOL`, `ARC_REL_TOL` * r). Else it reads as a surface with no
diameter.

**MCP shape.**
- `picks` takes `{model, id}` objects, not the issue's bare `[id, id]`. A
  feature id is a geometry hash local to one body, so the same id can occur
  on two bodies, and a part-to-jaw pair needs the body named. Every other
  pick tool takes the same object.
- Numbers are mm, as `list_features` gives them; the `lines` are the
  panel's words in the document unit.
- The tool row sits in the `box_pick` table, beside the other picking
  geometry row, so `tools.rs` (over 400 lines) does not grow.

**UI choices.**
- The entry is in the Display menu, not a new bar button: a button would
  move the bottom bar's layout and its pixels.
- It shares the "Look at a face" row instead of having its own group (the
  plan's choice). At the smallest supported screen (1366 x 768) the menu
  had only a few pixels to spare: a new group, or even one new row, made it
  scroll its last row out of sight (`layout_window_display_menu` failed;
  one new row ran 16 px over). One row with two entries keeps the menu's height; Measure is a
  click-in-the-view tool like Look at.
- Escape closes the panel only when nothing nearer wants it: an open
  Display menu (which closes on it), a popup, a modal, a focused field.
- Arming turns the Model pick mode to Edge (as the three-points pick turns
  to Vertex); closing turns it back unless the user changed it meanwhile.
- The readings are cached by (document version, active setup, frame) and
  read again when one changes. A pick that is gone is dropped and named.

**Remains (not in this change).**
- The machine table is not a pick body today, so it cannot be measured.
- The measured picks get no persistent highlight in the view.
- An operation dialog on a tab other than Geometry still swallows viewport
  clicks (`interact::op_pick_locked`), Measure's included.
- Exact B-rep readings wait for #4638 / #4639.

**Considered and dropped.** A Measure command in the History (it would
make a read look like an edit and dirty the document). Bare ids in `picks`
(ambiguous across bodies). Claiming `CHORD_CAP` for every mesh (an STL's
tolerance is not known to Camcraft).

**Cost to change later.** Small: the readings live in `pick::measure`, and
the UI and MCP only show them.
