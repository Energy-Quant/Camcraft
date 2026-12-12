## #5960 - Setup tools table and G-code listing on the SolidCraft kit table (slice 11, second PR)

**What was decided.** Two more surfaces draw through the SolidCraft kit's
`table_custom` (kit columns, kit rows, kit cells), and their own
`egui::Grid` or hand-laid row drawing is deleted:
- The setup's Tool list page (`tool_list_page.rs`): the "Tools in this
  setup" table (heads T, Tool, Size, Ops; a fifth, headless column holds
  the kit `Small` Edit button) and the "Time and travel" readout (heads
  Tool, Ops, Changes, Cut, Rapid, Est (min)). The own horizontal scroll
  area and the #1992 scroll bar gutter go: the kit table scrolls sideways
  itself.
- The G-code listing (`gcode_view.rs`): a headless kit table, one row per
  program line, the line number in the kit's monospaced cell and the code
  as a selectable label in the second cell. The cursor line is the kit's
  selected row (and the AccessKit selected item); the own cursor fill
  (`cursor_fill`) is deleted. The cursor law (the middle row of the view
  is the cursor) now counts in the kit's row height, from the first
  row's top as the last frame laid it out. Until a frame has measured
  that lead (a newly opened viewer), the cursor keeps its row and a
  queued click waits, so no guessed row is published; closing the viewer
  drops the measurement with the other view state.

The PR is `Refs #5960`: the tool settings grid stays with the form seam
(part 1's decision) and the machine overview waits for the kit bump
(below), so #5960 is not done.

**Behaviour kept.** Each pick goes through the same path as before: Edit
in the tools table calls `actions::target` with the tool (Properties
navigation, no command); a click on a G-code row or its code queues the
same cursor jump (view state, no command). The readout is read-only.

**Keyboard and AccessKit.** Each kit row is a button: Tab reaches it,
and Enter on a focused row clicks it. Enter on a tools row opens the
tool as Edit does; Enter on a G-code row moves the cursor there. This PR
adds no arrow-key row navigation: the kit table locks the arrow keys for
its cells only with cell selection (`Grid`), which these read-only
tables do not use. A row that takes the keyboard, or a cell that gets an
AccessKit scroll-into-view, asks the kit to reveal it
(`Table::reveal_row`), as part 1 found the kit table's sideways scroll
area takes the vertical scroll target. The helper that reads that request
(`revealed`) moved from the tool library list to `kit_table.rs`, which the
kit tables share. Pinned by
`enter_on_a_focused_row_below_the_fold_moves_the_cursor_there` and
`enter_on_a_focused_tools_row_opens_the_tool`.

**Editable cells.** Neither surface has an editable cell, so paste,
fill and range select (the kit `Grid` gestures) stay off; no batch
command is needed in this PR.

**Deviations (unavoidable at the pin, or left for a later PR).**
- The machine overview (`machine_grid.rs`) is not moved. On the kit table
  its eight rows take the kit's row height (36 points, against about 18
  points for the old touching rows), and the Machine page's "Change
  machine" buttons then fall below the Properties pane's fold at 720
  pixels: `the_machine_page_buttons_fit_without_scrolling_at_720_px`
  (#2105) and the two button-click tests failed with it. It moves with
  the kit bump that brings `Table::compact` (#5956). Its values wrap
  today; a kit row has one height, so the move also needs either a kit
  row whose height follows wrapped cell text (kit proposal) or a cut
  value with the whole value on hover.
- Density: `Table::compact` is not at the pinned rev (93b055fe); every row
  has the kit's default row height. The G-code listing shows fewer lines
  in the same window.
- The G-code code cell is an egui selectable `Label` inside the kit cell:
  the kit's cell text (`Text::MonoCell`) is painted, not selectable, and
  #1089 needs a drag-and-copy of the code without its numbers. Kit
  proposal: a selectable monospaced cell text that takes a coloured
  layout job.
- The G-code listing builds every row each frame (as before), so the
  AccessKit tree keeps every line; the kit's `row_visible` skip is not
  used.
- The trace pane's block list beside the listing keeps its own rows; it
  is not in this PR.
- The tool number clash text under the tools table is unchanged.

**Considered and dropped.** The kit `Grid` for the G-code listing: its
cells are not selectable text, so the #1089 copy would be lost.

**Cost to change later.** Low: each table builds its columns in one place;
the density bump (#5956) changes no code here but the row height.
