## #5960 - The holder outline points on the SolidCraft kit Grid (fifth PR)

**What was decided.** The point rows of the holder outline editor
("Edit outline…", #4390) draw through the SolidCraft kit's editable
`Grid` with a `GridSource` (`holder_form/outline_grid.rs`). This is the
first editable table on the kit `Grid`. Its own `egui::Grid` with
`DragValue` inputs is deleted. Chosen as the next slice because it is
one table in one file, with one apply command and behaviour tests, so
the `Grid` glue is proven on a small surface before the larger editable
tables (stack, cutting rows, profile points, fixture points) move.

**Behaviour.**
- A row is one point: Point (its number, read-only), Height and Radius (kit number
  cells in mm, edited on a click as the old boxes were) and a kit bin
  button. The first and the last point (on the axis) have no bin, and a
  bin shows only while more than three points are left (as before).
- One grid gesture (a commit by Enter, Tab or leaving the cell, a
  paste, a fill) changes the open draft as one whole: when one cell of
  it is refused, nothing of it lands. The draft is view state as
  before; "Apply outline" stays the one undoable command.
- A value is a length from 0 to 1000 mm (the old input's range), with
  or without "mm". Other text, an empty cell, a negative value or a
  value over 1000 mm is refused by the cell's name (for example `Point 2
  height: "abc" is not a length in mm`): the kit keeps the cell open
  with the reason, and the reason also shows in red over the grid until
  the next accepted edit, an Escape, Add point or a bin press (a
  point that comes or goes also closes an open cell edit). A paste below the last point adds
  no point (Add point does that).
- Apply outline takes a value that is still being typed (no Enter yet),
  as Enter would. When that text, or a refused value not yet put right,
  is no length, Apply outline refuses by the cell's name and lands
  nothing. Before, the boxes changed the draft at once, so there was no
  open edit to lose.
- Add point, Apply outline and Cancel outline, and the reasons, now
  stand over the grid, not under it: the kit rows are taller than the
  old rows, and under nine points or more the buttons fell below the
  fold of the editor column at 1280 x 720.
- The outline check (the steel the holder clamps) is unchanged: its
  reason shows over the grid, and Apply outline refuses it by name.
- The grid's view state is per holder and is forgotten when the editor
  closes or a point is removed.

**AccessKit names.** A cell is named by the kit: "{column}, {row}", for
example "Radius, Point 2". Before, the inputs were "Point 2 radius". A
bin button is named "Remove point k".

**Deviations.**
- The rows use the kit compact density (28 pt). The kit has no denser
  table yet (#6159).
- A value is typed, not dragged: the kit number cell has no drag.
- The grid has a kit head row (Point, Height, Radius). Before, the rows
  had no heads.
- The actions moved over the points (see Behaviour).

**Dropped.** A kit `Choice` or `Expression` cell for the arc of a point:
the old editor did not edit the arc either, so the arc stays as it is.
