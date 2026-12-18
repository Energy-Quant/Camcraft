## #6894 - Selection is session view state, not a tag in the document world

**Decided.**

- The `Selected` tag is gone from `schema.rs`. The selection is a small app
  type, `camcraft_app::selection::Selection`, that the UI `State` owns
  (`State::selection`). `SelectEntity` stays the one way to change it, but
  it no longer is a world `Command`: `SelectEntity::new(name).select(world,
  &mut selection)` (and `add_to` for a multi-selection) write the holder.
  No `execute_ephemeral`, no history step, no dirty flag; the UI still bumps
  `selection_version` so the highlight is re-sent as before.
- The holder keeps flecs entity ids, not names. A rename keeps the pick (as
  the tag did). A deleted entity's id is never alive again, also when flecs
  recycles its slot (the generation changes), so every read
  (`is_selected`, `names`) skips it: a stale pick never names a different
  object and never reaches `DeleteSelected`. After undo, redo and a delete,
  `State::drop_gone_picks` also prunes the holder.
- Defined behaviour: undo or redo restores an entity, never its pick (the tag
  did not survive a delete and re-create either). Open and new install a
  different world, whose ids mean nothing to the old picks, so
  `reset_for_open` (the one install path of new, open and browser open)
  clears the selection and the Models-click memory.
- MCP live keeps `SelectionContext`; it gains `selected_entities`, filled by
  `State::selection_context()`. `get_selection` reads the names from the
  context and drops a name the document no longer has. A headless session
  (no window) has no selection, so `selected_entities` is empty there.
- Saved files: the tag was never written. `project/wire.rs` builds each
  entity from explicit getters, and none named `Selected`. So no saved file
  carries it and nothing needs a migration. A test saves a document with a
  selection, checks that the file has none, and opens it.
- Document copy census (#7054): main classed the old tag as a session-only
  row (`row!(Selected, session)`). The tag is gone and `Selection` is not a
  component of the world, so the census has no row for it and needs none:
  the census guard reads only components on the world, and a copy never
  sees the selection. The row is deleted, not re-classed; the guard and its
  tests are unchanged.

**Why.** Commands take names, so the document does not need the selection;
a view-state holder keeps undo, save and the dirty flag free of it.
Removing the four `execute_ephemeral(SelectEntity…)` sites lowers the
`history_execute_sites` boundary count.

**Considered and dropped.**

- Names instead of ids: simpler to read, but a rename would drop the pick
  and a re-used name after delete and re-create could select the new
  entity. Ids with the generation check are exact.
- The `Session` of #6892 (`crates/app/src/session.rs`) or the
  `SessionPrefs` of #6893 (`app::prefs`): both were unmerged PRs, so this
  change does not depend on them. `Selection` is self-contained (one
  `Vec<Entity>`); when `Session` lands, the field can move from `State` into
  it with no API change for readers (`state.selection` becomes
  `state.session.selection`). `SessionPrefs` is persisted preference state,
  and the selection must never be persisted, so it is not the right holder.
- Removing `SelectEntity` entirely: `docs/process/code.md` names it as the
  selection change; keeping the type keeps that text true without a process
  change.

**Cost to change later.** Low: one field and one module in `crates/ui`, one
module in `crates/app`.

## The `get_selection` row of the MCP reference (2026-12-18, review fix)

**Chosen.** `docs/agents/mcp-tools.md` keeps the `get_selection` text of
`crates/app/src/mcp/tools.rs` exactly. The file is generated from the tool
table, and the drift test `the_committed_reference_matches_the_live_tool_table`
requires that. The extra sentence about the headless session is removed.

**Considered and dropped.** Add the sentence to the tool description in
`tools.rs`: it changes the text that MCP clients see, and this PR does not
need that change. A doc-only fix keeps the delta to one line.

**Cost to change later.** Low: one description string and a regenerated file.
