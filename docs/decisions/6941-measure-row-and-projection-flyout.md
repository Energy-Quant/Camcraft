## #6941 - Measure gets its own Display menu row; the projection pair becomes a flyout

**Decided (unattended, by the issue worker):**

1. **Measure features is a labelled check row under Look at**, after "Look at a work plane". The
   row is checked while the tool is armed and names its key, I. *Why:* the old place (a secondary
   icon button at the end of "Look at a face") drew nothing, because the kit has no `measure` icon,
   and the reporter could not find it. *Dropped:* a new icon asset. A check row shows its state with
   the kit's check box, like the other Look at rows, so no glyph is needed and none can be blank.
2. **The Perspective view / Orthographic view radio pair is one "Projection" flyout** that shows
   the current projection on the row, as the Display mode flyout does. *Why:* #5534 and
   `layout_window_display_menu` hold that every Display menu row shows at 1366 x 768 with no
   scroll. The new row would push the View options rows behind a scroll, and trimming one row
   keeps the menu at its height. *Dropped:* keeping Measure off the menu (the issue's reason for
   filing), and dropping the projection rows (P and the View menu's "Toggle projection" already
   switch the projection, but the menu would no longer show which one is on).
3. **`Cmd::Measure` is a command table row** ("Measure features", View menu, bare I). The Display
   menu row, the key and Search commands all run `measure_pick::toggle`. It is view state, not a
   document command, like Projection. Ctrl+I keeps the model import, and a focused text field
   keeps the key. *Dropped:* a pill toolbar button (the issue's "if there's room"). The compact pill
   already folds its buttons into the menu.

*Cost to change:* the flyout is one `Item::submenu` in `display_menu.rs`. Going back to two rows
means the tests in `tests/display_menu.rs`, `tests/page_layout_windows.rs` and
`tests/settings_graphics.rs` read the rows directly again.
