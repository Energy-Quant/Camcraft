## #5959 part 3 - the Theme door on the kit menu popup

**Decided.** The ribbon's Theme door (`panes/theme_door.rs`) is SolidCraft's
kit menu popup (`Menu::popup_with_bounds`), with the rows of View > Theme
(`view_menus::theme`): the switcher rows, "More themes...", and the
colour-vision modes under a heading. `theme_drop.rs` (186 lines of Area,
painter and per-row `interact`) is deleted. A pick queues the same command
as before; the current row is a choice that closes the list and queues
nothing. Owner decision of 6 Dec 2026: "Conform to SolidCraft in all cases".

**Keys.** Arrows, Home, End, Enter and Escape come from the kit's menu.
The list it replaces had none of these keys and no type-ahead; the kit's
menu has no type-ahead either, so nothing is lost. Pinned by
`theme_menu::{escape_closes_the_door_and_changes_nothing,
end_and_enter_pick_the_last_row,
home_and_enter_pick_the_first_row_and_keep_the_current_theme}`.

**Deviations the kit forces.**
- A row is a `CheckBox` (current row on) or a `Button` (Browse, More
  themes), not a `MenuItem`; the "(current)" text is the check.
- The list's width, row height and screen clamp are the kit's. The door
  tests that measured our own rows are removed; the kit's popup tests own
  that.
- The reason of a refused row (Browse in the browser build) is the row's
  tip; `theme_door::tests::browse_is_off_in_the_browser_with_its_reason`
  pins it, the structural test pins the disabled state.

**Not in this PR: the Appearance page on `prefs_appearance_page` (#5957
part 2).** The pinned kit has the page, but CamCraft cannot use it as it
is, and a local look-alike is not allowed. Gaps, for the owner to send
(#6159): (1) the page's scale is a continuous slider (`UI_SCALE`, step
0.05), CamCraft's UI scale is seven steps (`UiScale`); (2) the kit's theme
browser lists the kit's own theme files (`ThemeFile`), CamCraft's imported
`camcraft-theme/1` files and its Browse row have no place in it
(`custom_themes` takes kit `ThemeFile`s only); (3) the page and picker read
about 50 `prefs.*` / `ui.*` text ids that no catalog of the kit supplies;
`kit_text.rs` would need every English word, written by us. The page stays
CamCraft's three rows until these are decided.

**Dropped.** `settings_drop.rs` stays: it is a toggle for the kit app bar's
gear button now, not a dropdown.
