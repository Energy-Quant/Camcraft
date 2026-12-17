## #6302 - holder form and component editor rows on the kit (slice G3)

**Decided:** the holder form (name, taper, clamp, number rows) and the
component editor (name, code, gauge, side rows) of the tool library window
use the kit row. The taper and clamp pickers use the kit dropdown. The unit
`mm` of a number row moves inside the field, as on the other kit number rows.
The largest-diameter row keeps its value and its `mm` as two labels.

**Why:** the plain egui grids were the last raw label and control layouts of
this window. The kit row gives one label column, one control width and the
accessible name of the row.

**Dropped:** a kit dropdown that searches (the lists have at most 20 rows);
a change of the labels (tests and accessible names stay).

**Cost to change later:** low. Each row is one `prop_row` call.
