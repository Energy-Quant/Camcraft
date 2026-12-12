## #6191 - one layout fit rule replaces the pixel-exact fit tests

**Decided (maintainer, on #6191: "Yes, 1280x720").** At the minimum
window of 1280 x 720 logical px, each window and page keeps its primary
actions (OK, Cancel, Apply, Post, Next, Back and the like) and each
refusal or Blocked state reachable. The body may scroll. A primary action
that no scroll brings whole into view fails.

**Decided by the worker (unattended):**

- One shared helper, `crates/ui/src/egui_app/tests/fit_rule.rs`:
  `reachable_at_min_window(h, who, room, labels)` sets the window to
  1280 x 720 and calls `assert_reachable`, which scrolls each label into
  view with the AccessKit `ScrollIntoView` action (kittest
  `scroll_to_me`, what a user does with the wheel) and asserts that a copy
  of it stands whole in the room (the Properties leaf, the screen, or a
  window rect), on the screen and inside egui's clip (its interact rect
  holds its whole rect, so a scroll area or a footer band cannot cut it).
  `Which::Lowest` and a role pick one copy of a shared name (the footer
  Close, the climb check box). Three tests pin the helper: a scrolled
  button passes; a button below the window with no scroll, and a button
  on the screen but clipped, fail. Chosen over a hover hit-test: the
  interact rect is egui's own clipped hit area, and it needs no pointer.
- The page law `assert_page_layout` keeps its order and its "across the
  leaf" checks. It loses "starts above the leaf's bottom" (the no-scroll
  pin). Each page test adds `assert_page_reachable` for its actions.
- Same-row tolerances (1 px to 30 px), equal widths, shared left edges,
  "centred within 2 px", "same size within 1 px" and "fits without a
  scroll" pins became order checks plus the rule, or were dropped.
- Kept unchanged, as they pin a kit token, a render or a behaviour, not
  a window fit: the kit's ribbon height and button size, dropdown
  metrics, app bar height and menu title size; the gap scan of
  `view_under_cards` (render); the folded-card place tests (revD
  behaviour: a card folds and opens at its own place); the card frame
  gaps; the overflow tiers of narrow cards; the narrow-window
  reachability tests (stricter than the rule; they still pass).
- Pixel-only pins found in the second pre-review: `bar_fits_its_buttons`
  (pill width, centre and bottom edge to 1e-3), the key card test (20 px
  under the view top) and `layout_shell_folded` (16 px edges, strip under
  40 px, no tab-bar height) keep only their containment and behaviour
  asserts. `each_theme_has_the_ribbon_rows_of_the_table_or_larger` held
  only row-height floors and is removed (the maintainer's decision on
  #6191 permits the drop). Six tests were renamed to match what they now
  assert.
- A node with no egui widget rect in the frame just drawn fails the rule.

- One product fix: the rule found that the operation page's failed band
  cut its "See Issues · N moves from an earlier run, not current" link at
  the card's right edge at 1280 x 720 (and at 1024 x 640). The link label
  now wraps in the room right of the state word (`op_page/band.rs`),
  as the band's other sub lines already do. Pinned by
  `page_layout_contour::a_failed_run_is_one_line_whose_see_issues_link_opens_the_issues_card`,
  which fails on main. Truncating the label was dropped: it would hide the
  "earlier run" warning.

**Dropped:** removing the other "REMOVE" rows of the coordinator's list.
They pin kit tokens, a render or a behaviour, not a window fit; removing
them would lower the test count with no gain for #6159.

**Cost to change later:** low. The minimum window is one constant,
`fit_rule::MIN_WINDOW`.
