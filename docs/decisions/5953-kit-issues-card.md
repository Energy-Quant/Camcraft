## #5953 - The Issues card rows and its folded pill draw through SolidCraft's kit

**What was decided.** The rows of the Issues tab draw through the kit's
`report_card`, and the folded Issues pill draws through the kit's
`viewport_status_row` (`StatusKind::Attention`, or `Result` when there is no
issue). The drawing code that this replaces is deleted: the row painter of
`issues_card.rs`, the pill and its measures in `workspace/issues_fold.rs`,
and `crates/ui-kit/src/pill.rs` (it had no other user). The behaviour of
#5887 and #5899 stays: the card opens on a failure at its row, the refusal
text stands in the Issues card only, a refusal stays on the pill while the
card is closed.

**Why.** Owner decision of 6 Dec 2026: CamCraft conforms to SolidCraft in
all cases; a gap goes to SolidCraft as a proposal, no look-alike copy
stays. The kit has the icon masters it asks for by name (`warning`,
`delete`, `copy`, `status_pin`); CamCraft's own kit icon set gets these four,
drawn from scratch (`layout/kit_icons.rs`).

**Deviations the kit forces (each is a proposal for SolidCraft).**
- `report_card` has a fixed Report and Delete button on each card and no
  slot for a row's own action. Report opens the Report door (a real action).
  Delete cannot delete a derived issue: it says on the status line that an
  issue goes when its cause is fixed. The row's fix button is the kit
  button right under the card. Proposals for SolidCraft: optional (hideable or disabled) actions and a row
  action slot on `report_card`; `StatusItem.clearable`; an "Open Issues"
  accessible name on the status pill.
- The card paints one line of its summary and three lines of its code; a
  long cause is cut with the whole text in the hover and in "Copy details".
  The old row wrapped a failed cause. The whole cause is in the card's
  accessible name, its hover and "Copy details" (a test pins the keyboard
  route: focus the row, Enter, Copy details). The expanded fields are only
  Level and Operation, and the code line is the cause cut to one line.
- Every level (failed, stale, review, note) gets the kit's `warning` tile;
  they differ by its tint and the subtitle word only.
- The fix button floats beside the card and is not centred on it; two cards
  can have different right edges.
- The pill's accessible button is named by the counts only ("1 failed"),
  not "Open Issues".
- When the kit's weight fonts are not bound (the panel engine refused the
  fonts and says so) the pill is not drawn, and neither are the cards: the
  counts and a refusal then show only on the status line.
- The two inert kit controls keep the kit look and say what they are in our
  catalog (`layout/kit_text.rs`): Delete is named "Delete - not available
  for issues", the pill's close "Issues cannot be cleared", its hover "Issues
  go when their cause is fixed" (no Esc: no key is wired). A click says the
  same on the status line. Tests pin both.
- `viewport_status_row` hangs from the top centre of the room it is given
  and always draws a close button; its details card opens below the pill.
  CamCraft gives it a room whose top centre is the pill's lower-left place;
  the close button says that the pill cannot be cleared (a refusal must not
  go); the pill has no details card (`has_key: false`) because it would open
  below the bottom edge: the Issues card is the details. Proposal:
  `StatusItem.clearable` and an anchor for the card above the pill.
- The kit's card has no marked state: the row that the card was opened at
  (#5887) stays first and is scrolled into view, but the 1 px accent edge
  is gone. The card does not open that row by itself: an open row is
  taller than the 172 pt card and would push the tab row out of reach.
- The kit has no count-by-level summary: the CamCraft text is the setting.
  The running job's words are dropped, not cut, when the pill has no room.
- The failure toast with a "See Issues" link is not in this PR (below).

**New dependency.** `solidcraft-ui-text` (same git rev as the kit, already
in `Cargo.lock` through it) is a direct dependency of `camcraft-ui`: the kit
reads its words by id and the host installs the catalog. CamCraft installs a
six-id English catalog of its own words (`layout/kit_text.rs`); without it
the report card reads `ui.crash_card.report`. This is the one item that
needs the maintainer's word before the merge.

**Considered and dropped.** A local `report_card`-like row; a hidden Delete
button (the kit cannot hide it); a pill at the top centre (it meets the
"Generating" overlay).

**Not done here.** #5954 (card fold remainders): the kit gives the header's
rectangles, not a component for text in its free room, so `fold_header`
and `fold_state` stay. The kit toast for a failed generation is not wired.
