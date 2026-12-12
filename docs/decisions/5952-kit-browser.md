## #5952 - Browser rows on the SolidCraft kit's Browser (slice 2, part 1: rows)

**Decided.** The Browser tree is drawn by `solidcraft_ui_kit::browser::Browser`
(`egui_app/browser_kit.rs`). CamCraft gives the kit one `Node` for each row of
its own tree data (`browser_tree`, `tree_rows::Row`, `Leaf`). It maps the
kit's events to the same commands as before:

- `Click`, `Select` and `Open` go to the row's click law. CamCraft's selection
  stays one entity.
- `Eye` goes to the view toggle, and `Activate` to `ActivateSetup`.
- `Fold` goes to the `FoldMemory` that replaced `browser_expanded` and
  `expanded_model_groups`.
- `Move` goes to `ReorderOperation`.
- `Menu` opens the existing row menus.
- `RenameRequested` starts the model group's rename.
- The refused row's action calls `issues_view.ask` (#5887).

The kit keyboard is on. Every row is one selectable kind to the kit, so the
arrows walk the rows, Left and Right fold, Enter opens a row as a click does,
and F2 renames a model group.

CamCraft's own row drawing is deleted: `painted::tree`, `tree_glyphs.rs`,
`tree_disclosure.rs`, `tree_badges.rs`, the state column painter of
`tree_state.rs`, the operation drag line, and the hand-placed geometry of the
rename field.

**Why.** Owner decision of 6 Dec 2026: CamCraft conforms to SolidCraft in all
cases, uses the kit component as is, and puts only its own content inside.

**Deviations, each forced by a rule or a missing kit part, each to go:**

1. *State word.* The kit row has no clickable state word (gap 1 of the kit
   migration plan). Interim, as planned:
   - The row wears the kit's warning or error mark (`Row::status`).
   - A refused row (failed, blocked, post refused) has a trailing
     "Show <name> in Issues" action that opens the Issues card at its row.
   - A quiet or warned row shows its word as the kit row's count text.
   - A refused row shows the mark and the action, not the word. At the
     Browser's width the kit row cuts its trailing texts before the name, and
     "Con… refu…" named nothing.
   - The word stays the row's accessible value and starts its tooltip. The
     refusal stays visible in the row (Prime Directive: a refusal is never
     silent).
2. *Op status badges.* The small badges over an operation's glyph (#661
   section 7: never, stale, ok, warning) are gone. The kit has a badge slot
   (`icon_badge`), but it draws only kit masters. The same state now shows as:
   - the row's mark: none for never and current, warning for stale, review
     and warnings, error for a refusal;
   - the word: never, current, stale, review;
   - the Properties band's state line, which is unchanged.
3. *No reason on the row.* A refused row's tooltip is its word and the
   operation's kind; the reason of the refusal is told in the Issues card
   only (owner, 7 Dec; #5887). A row with a state carries its other text
   (warnings, flow marks) in the tooltip too, so the name keeps its room.
4. *Row glyphs.* The kit draws icons by name from the installed set, on a
   fixed 64-unit grid with no `viewBox`. CamCraft's row glyphs are 24-grid
   SVGs and PNGs, and SolidCraft's own artwork needs written permission
   (LICENSE-BRAND 3a). Until the glyphs are kit masters (#5889 P2), CamCraft
   paints its own glyph texture into the kit's 16-point icon slot. The row
   names an icon the set does not know, so the kit lays the slot out and
   paints nothing there.
5. *Eye and marks.* Four kit masters were added to CamCraft's set, our own
   strokes on the 64 grid: `eye`, `suppress`, `warning`, `error`. Without them
   the kit paints no eye.
6. *Accessible names.* The kit row publishes registry handles, not AccessKit
   names. CamCraft adds "Browser: <name>" to the kit row's response, with the
   state word as the value. It also adds hover-only "Hide/Show <name>" and
   "Expand/Collapse model group <name>" nodes over the kit's own targets.
   These draw nothing, and a click there lands on the kit row.
7. *Drop after.* The kit has drops before a row and into it. An operation row
   takes both: before is "before" (the top 30 percent of the row, the kit's
   zone) and into is "after" (`ReorderOperation.after`).
8. *Model group rename.* This uses the kit's `Rename::Host`. The kit reports
   F2 or a slower second click, and CamCraft's own name field
   (`model_group_menu::tree_rename`) opens over the kit row's label rect.
   Enter commits and Escape cancels, as before. The kit's inline editor
   commits when it loses focus, which closed the group page's
   "Add models…" picker. The kit keyboard waits while a widget has focus,
   so the name field gets its own Enter, Escape and arrow keys. The arrow
   keys walk all rows, also the rows out of view: each row is a kit
   `row`, and the kit scrolls the cursor's row into view.
9. *Fonts.* `browser_kit::show` binds the kit's weight families when the
   context lacks them (`workspace::bind_weights`, as the panel cards do) and
   draws the rows from the next pass. Without the families, the kit's text
   layout panics.
10. *Menus.* A row menu hangs under its kit row. When that row is out of view,
    it hangs at the top of the rows. On a pass with no rows drawn, it waits.

**Owner feedback (7 Dec), in this PR.** The tool library row is now named
"Project tools", with the tooltip "Every tool in this project". A setup's tools
row is now "Tools in this setup", with the tooltip "The tools that this setup's
operations use, with their tool numbers". The page and command ids are
unchanged.

**Not in this PR (split).** The row menus still open CamCraft's own menu
panels (`NodeMenu::Host`); they become `NodeMenu::Items` in part 2, with the
menu slice. The kit's search field is off: it needs the rows of closed
branches. Shift range select gives one entity, because CamCraft's selection
is one entity.

**Dropped.**
- Keeping `painted::tree` with kit tokens: a local look-alike, which the owner
  ruled out.
- A kit rev bump: the pin has every module used here.

**Cost to change.** The interim state word, the host-painted glyph, the
accessible-name nodes and the host rename field are each one function in
`browser_kit.rs` or `model_group_menu.rs`. When the kit gains a row state slot
and the glyphs become kit masters, they are deleted.
