## #5959 - Context menus and the Display menu draw through SolidCraft's kit menu

**What was decided.** Four menus become a `Vec<Item>` on the kit's menu
popup (`Menu::popup_with_bounds`, `Menu::button_items`,
`Menu::context_items`); the picked id maps to the same state write or
command as before. The Display menu of the viewport (`display_menu.rs`), the
more-menu of the operation page (`op_page/menu.rs`), the "Copy message"
menu of the error text (`error_text.rs`) and of the status line
(`panes/status_bar.rs`). CamCraft's own popup frame, scroll area and row
drawing for them are deleted. Every row keeps its command or state write;
arrow keys, Enter and Escape come from the kit.

**Not in this PR.** The Browser row menus (`tree_menu.rs`,
`model_group_menu.rs`, `fixture_menu.rs`, the Browser "View" button) stay out:
PR #5995 moves the Browser rows to the kit and touches the same files. The
menu bar menus, the recent-files, theme and settings drops and the tool
library menus follow in a second PR (`Refs #5959`).

**Deviations the kit forces.**
- The Display mode choice was a drop-down in the menu. The kit menu has no
  embedded drop-down, so it is a flyout row ("Display mode", the current mode
  on the right) with five radio rows. One click more to change the mode; the
  menu keeps its height at 1366 x 768.
- A group title is a painted heading of the kit, not an AccessKit node. The
  rows under it are nodes with their checked state.
- Hover text of an enabled row stays on the kit's `tip`; the "Ctrl+Z
  restores it" hints of Clear toolpath and Delete operation are dropped.
- The "..." trigger of the operation page is the kit's small button.

**Why.** Owner decision of 6 Dec 2026: CamCraft conforms to SolidCraft in all
cases; a gap goes to SolidCraft as a proposal, no look-alike copy stays.
Proposals for SolidCraft: a drop-down row inside `Item`, and a heading row
with an AccessKit label.

**Gap: no SolidCraft screens beside ours.** The Done-means line "screenshots
next to the SolidCraft screens" is not met. The kit gallery is not built on a
lane through the pinned dependency in this PR, so the kit's own menu was not
rendered beside ours. The menus draw through the kit's own `Menu`, so the
look is the kit's by construction; the before and after shots of CamCraft stay
on the external evidence branch. A side-by-side with the kit gallery is left
to the reviewer or the maintainer.
