## #5959 - The app bar menus, the recent-files lists and the tool library menus draw through SolidCraft's kit menu

**What was decided.** The second slice of #5959 moves these menus onto
the kit's menu popup (`Menu::popup`, `Menu::popup_with_bounds`,
`Menu::button_items`, `Menu::button_items_output`):

- the menu bar's menus (`panes/menu_bar.rs`): each title opens a
  `Vec<Item>` built from the command table (`panes/menu_rows.rs`), with the
  table's shortcut hint on the row (`Item::key`), the ribbon's enabled
  rule, and the reason on hover when a row is greyed;
- View > Panels and View > Theme (`panes/view_menus.rs`): kit check rows,
  a separator, and the "Colour vision" kit heading;
- the File menu under the kit's File button and the Help menu under the
  kit's Help button (`panes/app_bar.rs`);
- the "More" overflow menu of the bar (`panes/app_bar_row.rs`): the hidden
  menus as kit submenus, then the quick actions and Home;
- the recent-files lists under Open and Model (`recent_drop.rs`), with
  "Open example" as a kit submenu;
- the tool library's Import… menu (`tool_library_dialog/list_header.rs`),
  the three Recipes menus (`recipes_actions.rs`) and the stack's swap menu
  (`stack.rs`).

Each row records what it runs. A pick runs the same path as the row it
replaces: `run_direct` for a table command, the View door's layout
request, the Theme door's command, the Help rows' windows and link,
`OpenRecent` / `ClearRecent` / the dialog for a recent row, and the same
draft or state write in the tool library. CamCraft's own popup frame, row
painting and egui menu buttons for these menus are deleted. Arrow keys,
Enter, Escape and the flyouts come from the kit. While one menu of the bar
is open, the pointer on another title opens that one.

**Not in this PR.** `settings_drop.rs` and `theme_drop.rs` stay as they are:
they wait for the settings work of #5957 and the theme work of #5964. The
Browser menus stay with PR #5995. The issue stays open (`Refs #5959`).

**Deviations the kit forces.**
- A kit menu row is an AccessKit `Button` (or `CheckBox` / `RadioButton`
  with its checked state). The recent-files rows were `MenuItem` nodes; the
  tests now find them as buttons.
- A group title ("Colour vision", "A name the document has") is a painted
  kit heading, not an AccessKit node.
- A disabled kit row cannot be picked. A recent file that is gone keeps an
  enabled row that says "(missing)", so that its pick still refuses it by
  name in the status line; it is no longer greyed.
- An empty examples folder greys the "Open example" row, and its hover
  says "No example projects"; before, that text was a greyed row inside the
  submenu.
- The recent list's width is the kit's. The theme token `recent_width` is
  accepted, has no effect since #5959: theme files that set it still load
  (a test pins that it loads and sizes nothing). Issue #6083 proposes its
  removal.
- The kit has no mnemonics (Alt+letter) and no F10 bar activation; the old
  egui menu bar had none either, so nothing is lost.

**Why.** Owner decision of 6 Dec 2026: CamCraft conforms to SolidCraft in all
cases; a gap goes to SolidCraft as a proposal, no look-alike copy stays.
Proposals for SolidCraft: an AccessKit `MenuItem` role for menu rows, a
heading row with an AccessKit label, an enabled row with a faint label
(for a row that refuses by name), and menu titles as data in `AppBar`
(today the bar takes only the File title and reports its click). A painted
group heading has no AccessKit label (the kit draws it as paint only), so a
screen reader does not read "Colour vision" or "A name the document has".

**Dropped.** Keeping the hand-painted recent list (a look-alike of the kit
menu), and drawing the bar's titles through the kit's File button alone
(the kit bar has one File slot only).
