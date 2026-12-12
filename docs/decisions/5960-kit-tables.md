## #5960 - Tool library list on the SolidCraft kit table (slice 11, first PR)

**What was decided.** The tools list of the tool library window
(`tool_library_dialog/list.rs`) draws through the SolidCraft kit's
`table_custom`: kit columns, the kit heading row, kit rows and kit cells
(`Text::Cell`, `name_cell_with_hint`, the kit `Small` button). The own
`egui::Grid` drawing of the rows is deleted. Each head from T to Recipes
is a kit `sort_header`; the order (`Sort`: A to Z, Z to A, listed) is view
state in egui memory and runs no command. The row drawing (`thumbs`) is
scaled down to the kit row height. The "no match" text is the kit table's
own empty note. The PR is `Refs #5960`: the other tables follow.

**Why.** Owner decision of 6 Dec 2026: CamCraft conforms to SolidCraft in
all cases; the kit component is used as is with CamCraft content in it,
and the own table drawing goes. The tool library list is the first table
of slice 11 that is a table (a row per tool, columns of facts).

**New kit behaviour and its command paths.**
- Sort: view state only (like the category rail and the search), no
  command; pinned by `the_name_head_sorts_the_rows_and_lands_no_command`.
- Range select, TSV copy and paste, fill down, clear: these are the kit
  `Grid`'s gestures for editable cells. The list has no editable cell (a
  tool changes in the editor through `ChangeTool`, a catalog tool enters
  through `AddTool`), so this PR uses the kit table without `Grid` and
  the gestures are off. Reason: no command edits one field of several
  tools at once today, and a paste with no command behind it would be a
  silent edit path. They come with the first editable table (the
  per-material recipe table) together with a batch command that refuses
  an invalid tool value by name and is one undo step.

**Deviations (unavoidable at the pin, or left for a later PR).**
- The tool settings grid (`tool_settings_grid.rs`) is a label-left
  property form with conditional rows, combos and hints, not a table; it
  moves with the form seam (slice 13), not onto `Grid`. Recorded here so
  that #5960 is not closed by this PR.
- Density: `Table::compact` and `Grid::density` are not at the pinned rev
  (93b055fe); the list uses the kit's default row height until the kit
  bump (#5956).
- The row drawing is smaller than before (the kit row is lower than the
  old 44-point cell); it is scaled, not cut.
- The "in document" mark is drawn in the kit cell ink; the kit has no dim
  cell text style.
- The setup Tools page table, the machine grid and the G-code list are
  not in this PR.

**Rows scrolled into view.** The kit table's sideways scroll area takes
the vertical scroll target too, so a row that took the keyboard (Tab) or
got an AccessKit scroll-into-view did not reach the list's vertical area
(`every_catalog_row_paints_its_kind_glyph` showed it for the 11th row).
Such a row now asks the kit to reveal it (`Table::reveal_row`), the kit's
own way to reach the outer area: when the kit's row button or a cell
takes the keyboard, and when a cell gets the AccessKit request (read
before egui consumes it, by the cell's id). Pinned by
`a_focused_row_below_the_fold_scrolls_into_view` and
`every_catalog_row_paints_its_kind_glyph`.

**Sort order.** A to Z and Z to A both put a row without the value (no
tool number, no flute count, no holder, no gauge) last; equal values go
by name. The row drawing keeps its one-point line when it is scaled.

**Considered and dropped.** The kit `Grid` with read-only cells (it gives
range select and TSV copy for free): its cells read as "column, row" to
AccessKit instead of their text and it builds only the rows on screen,
which breaks the list's label tests and the search; a read-only list
gains little from it. Keeping `egui::Grid`: against the owner decision.

**Cost to change later.** Low: `list.rs` builds its columns in one place;
moving to `Grid` is a `GridSource` over the same rows.
