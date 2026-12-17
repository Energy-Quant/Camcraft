# 5962 slice 8: the operation page keeps to its pane

Issue #5962, slice 8. Bug: on an operation page at 1280x720 the button
"Delete operation" is cut off at the right edge of the Properties pane, and
fields run to the edge without a right border.

## Cause

A row that is wider than the pane (a dropdown with a long shown name, a pair
of radio buttons) widens the content rect of the page. egui never shrinks a
ui below its content, so each later row, the scroll area and the action bar
take the wider width. The action bar puts "Delete operation" at the right
edge of that wider rect: past the pane.

## Chosen

- `layout::pane_cut` gives the room of a ui cut at the right edge of its
  host's clip (the clip of the scroll area or pane). No value is stored: a
  dialog or the tool library next to a docked pane uses its own clip. The cut
  is never narrower than 40 pt.
- A kit row (`kit_row::row`) and the action bar (`status::action_bar`) always
  draw in a child ui of that room. The child ui is there on both sides of the
  pane edge, so widget ids and a focus do not change when the pane is resized
  across the edge.
- `kit_dropdown` cuts a long shown name to its column (truncate wrap mode) and
  shows the full name on hover.
- The accessible tree reports the pane's own rect, not the widened one, so a
  test can tell a control that lies outside.

## What the tests cover

`tests/op_pane_width.rs` walks every operation page and tab (and the plan-B
fold groups of 2D Contour) at 1280x720, 1366x768 and a window of 730x720 (a
pane of about 160 pt, the dock minimum). Each action-bar button and each
input (number, text, dropdown) that has a rect of positive width must lie in
the Properties pane (2.5 pt of clip slack). A node that is missing or has no
width is skipped. The walk reaches more than 50 tabs and 500 controls.
Other tests: Delete is enabled, inside the pane and the window, and a pointer
click deletes the operation; a focused field keeps its focus when the page
crosses the pane edge; a host beside a widened pane keeps its own width; a
cut dropdown name shows in full on hover; a row of several controls (the
Heights row) keeps its room in a widened page.
Mutations turn them red: a child ui only when the cut is active, a dropdown
without hover or without truncation, a cut that ignores the clip, and an
unclamped action bar.

## Limits

- The too-wide row itself (a radio pair, a hint after a field) still enlarges
  the scroll content: it draws past the pane and the pane clip hides the
  rest. Only the rows and the bar after it keep to the pane.
- The radio pair rows ("The part is", "Hand") are not changed here: the
  segmented and dropdown change of #6302 (PR #7329) replaces them.
- The clip of the dock is 2 pt wider than the pane rect, so a control that
  fills the visible pane ends up to 2 pt past that rect.

## Dropped

- Wrapping every row's controls onto a next line (`with_main_wrap`): the
  spindle row grew past the pane on each Feeds page.
- Capping the width of the scroll area only: the widened rows stay.
- A label width from the cut room in `layout/form.rs`: the Heights-style row
  keeps its room without it (the test stays green with and without the change).
- A pane edge that the pane notes in a stored value: it leaks to every other
  host of kit rows (a dialog), so the clip of the host is used.
