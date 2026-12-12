## #5987 - Machines list: natural alphabetical order

The Machines pane shows its rows through `display_order`: the machine
name, case-insensitive, with a run of digits compared by its value
("Tormach 770M" before "Tormach 1100MX"). Text order breaks a tie, so the
order is total and stable.

Chosen: sort only the shown row indices. The list, its load order, the
machine ids and the selection (an index into the list) do not change, so
a Refresh or a filter change keeps the selection on the same machine.
Dropped: sorting `list` itself (it would move the selection index and
break the test that pins the catalogue to the library order).

Tests that click a row now scroll it into view first: a sorted list can
put a row below the pane's clip edge. Cost to change: one function.
