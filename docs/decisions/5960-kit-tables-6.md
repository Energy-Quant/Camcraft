## #5960 - The tool profile and cutter points on the SolidCraft kit Grid (sixth PR)

**What was decided.** The points table of the tool shape window's
Profile tab draws through the SolidCraft kit's editable `Grid` with a
`GridSource` (`tool_points_grid.rs`). The table is shared: the holder
outline ("Draw holder") and the cutter outline ("Draw cutter") use the
same glue, so one PR moves both. The old `points_grid` (an `egui::Grid`
with `DragValue` inputs) is deleted. Chosen as the next slice after the
holder outline editor (#6274) because it reuses that glue most
directly: the same point type (`SpunPoint`: height, radius, arc), one
apply command for each outline, and a live outline check.

**Behaviour.**
- A row is one point: # (its number, read-only), Height, Radius and Arc
  (kit number cells in the unit in use, edited on a click), and one
  column with a kit bin button that removes the point (every row, as
  before) and a "+" button that inserts a point after it (not on the
  last point, as before). The "+" is a plain button: the kit's plus
  glyph is not in this app's icon set, so the kit's plus button drew
  nothing.
- Parametric: the cells are read-only and the two buttons are greyed,
  as before. An edit left open in Custom, and its refusal, are dropped
  when the outline goes back to Parametric.
- One grid gesture (a commit by Enter, Tab or leaving the cell, a paste,
  a fill) changes the draft as one whole: when one cell of it is
  refused, nothing of it lands. The draft stays view state; Apply
  profile and Apply cutter stay the one undoable command each.
- A value is a finite length in the unit in use, with or without the
  unit (mm or in). This is main's range: the old inputs took any finite
  number (`UNBOUNDED`), so no range is looser or tighter. Other text, an
  empty cell, or a value that is not finite (also after the inch to mm
  conversion) is refused by the cell's name, for example
  `Point 2 height: "abc" is not a length in mm`, and a length past the
  largest finite one (for example `1e309`) is refused as `Point 2 arc
  must be a finite length in mm`. The kit keeps the cell
  open with the reason, and the reason shows in red over the grid until
  the next accepted edit, an Escape, or a press of "+" or a bin.
- A commit of the text that the cell shows keeps the exact value: the
  three (mm) or four (in) decimals of the cell do not round a point that
  the user did not change.
- Apply profile and Apply cutter take a value that is still being typed
  (no Enter yet), as Enter would. When that text, or a refused value not
  yet put right, is no length, the apply is refused by the cell's name
  ("profile not changed: ..." or "cutter not changed: ...") and nothing
  lands.
- A draft replaced outside the grid (another tool, undo or redo, a
  reload, Parametric following the numbers) drops the grid's open edit
  and its refusal: the grid keeps the draft it last drew and compares
  it each frame and at Apply. So an open "Point k" cell never lands its
  text on the new draft's point k, and a reason of the old draft never
  blocks Apply (pre-review of #6284). The holder outline editor of
  #6274 keys its draft by component and replaces it only in "Edit
  outline…" after a close, so no path there was found to carry an old
  edit; its `open` now drops the grid state too, as a guard.
- An arc radius takes any finite length, up to `f64::MAX`. A test pins
  that such an outline is refused or flattens to finite points only
  (`a_huge_arc_never_gives_a_non_finite_outline`, crates/tools): a NaN
  point would pass the size test. The probe found no such case; main
  has the same path, and no code of the check changed.
- The outline checks are unchanged: `holder_check` and
  `cutter_profile::check` still refuse a degenerate outline by name,
  live and at Apply, whatever the cells hold.
- The table has no inner scroll area any more: the kit rows are taller
  than the old rows, and the old 150 px table hid rows. The page
  scrolls. Apply profile and Apply cutter stand in the left column, over
  the table, so they stay reachable at 1280 x 720.
- The table is 280 points wide (about the side view's width under it).
  The view column of the shape window has no width left over after the
  controls column, and the kit table fills the width that it gets, so
  without a width it shrank to its least width and the values read
  "5...".

**AccessKit names.** A cell is named by the kit: "{column}, {row}", for
example "Radius, Point 2". Before, the inputs were "Point 2 radius". The
buttons are "Insert a point after point k" and "Remove point k" (before:
"+" and "×").

**Deviations.**
- The rows use the kit compact density (28 pt). The kit has no denser
  table yet (#6159).
- A value is typed, not dragged: the kit number cell has no drag.
- The cells show the number without its unit; one weak line over the
  table names the unit and says what height, radius and arc mean
  ("in mm: height from the tip, radius from the axis; arc 0 is a
  line"). The kit draws the cells in a monospace face, and in 280
  points "22.5 mm" did not fit. A typed unit is still read. The old
  heads ("height mm", "radius mm", "arc") had hover hints; the kit
  heads have none, and at this width the Radius head shows as "Rad...".
- Text with a decimal comma ("1,5") is refused by name.

**Dropped.** Memoising `cutter_profile::check` per frame (the cutter
view calls it each frame on main too): not part of the table move; it
stays as it is.
