## #5960 - Read-only lists on the SolidCraft kit table (slice 11, fourth PR)

**What was decided.** Five read-only lists draw through the SolidCraft
kit's table (`table_fitted`, kit heads, kit rows, kit cells) by one shared
glue module, `kit_rows.rs`: the Post dialog's Operations tab, the tool
library's user holders and library holders (one folding kit section,
`Table::group`, for each taper), and the "My library" component rows and
document component rows. Their own `egui::Grid` drawing is deleted.

**Behaviour.** A row is picked by a click on the row or on any of its
cells, or by Enter or Space on the focused row (the kit row is a button,
reached by Tab). The pick does what the old name click did: a holder
opens its view or the component editor, a component row becomes the
picked row (view state). A Post dialog row is a kit row button, so it
is a Tab stop, but a click, Enter or Space on it picks nothing and lands
no command (the old rows were plain labels). A taper section
folds and opens (pointer, Enter or Space on its heading); the fold is view
state in egui memory, not a command. A row that takes the keyboard, or
whose name cell gets an AccessKit scroll-into-view, asks the kit to reveal
it (`Table::reveal_row`). The kit's selected row shows the picked
component, and the picked row is also the AccessKit selected item (the
kit row reports "selected" as a button state only).

**AccessKit names.** A row is named by its record's name (the first
cell). When two shown rows share a name, each is named "name (id)", so no
two rows share an egui id.

**Deviations.**
- The Operations tab's columns are now Operation, Setup, Kind, Status:
  the kit's first column is the row's name column.
- The taper heading is the kit's section heading (upper case, with a
  count) and it folds. Before, it was a small grey row that did not fold.
- A component name's hover hint is "pick this component", not its id.
- The "in document" mark uses the kit cell ink (the kit has no dim cell
  style; same as part 1).
- The rows are the kit row height; the lists are longer than before.
- The tables fit their width (`table_fitted`): a long cell is cut and
  shows in full on hover. The holder list's last column stays in the
  window (#4456).

**Not in this PR.** The editable tables (component stack, cutting data
rows, profile and outline point lists, the convert list with its ticks)
need the kit `Grid` with a batch command for each paste and fill; the
Machine page grid waits for a denser kit row (proposal on #6159); the tool
settings grid and the label-left property forms go with the form seam.

**Considered and dropped.** One kit table call in each file: the five
lists share the same head, row and pick code, so one module keeps them
equal.

**Cost to change later.** Low: each list builds `kit_rows::Row` values;
a sort or a filter goes into `kit_rows` once.
