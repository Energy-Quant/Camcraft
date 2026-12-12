## #3393 - Saved cut recipe actions in the browser

**What was decided.** Save a recipe from its operation's context menu. Open
the saved recipe list from the browser's operation menus. Let the user
choose the current geometry pick or stock when applying a recipe. Show a
confirmation when the library reports that the name already exists.

**Why.** The browser already exposes operation actions and identifies the
active setup. The existing library owns name handling and persistence.
`ApplyCutRecipe` owns validation and operation creation, so the UI shares the
command's refusal text and one-step undo.

**Considered.** A separate library window would add another place to manage
operations and another path to reach the same commands. Moving the entry
point later would require changing the browser actions and their tests.

### Takeover refresh: the kit Window and the kit menu

**What was decided.** The save and apply dialogs use the kit Window
(`kit_window.rs`, #5958). The save dialog holds a typed name, so it is a kit
editor window: only its title-row close drops the draft. The apply dialog is
a closable kit window. The app bar's Operations menu, which is the kit menu
(#5959), gets the row "Apply Cut Recipe…" from the command table, after
Generate. The browser's context menu rows stay where they were. The operation
name helper uses `model::name_is_free`, the name check of `main`, and refuses
when no name is free instead of reusing a taken name.

**Why.** The UI owner asked for the kit Window and the kit menu
(https://github.com/NeoTech/Camcraft/pull/5287#issuecomment-7525528159).
`docs/ui/structure.md` puts a form the user fills in the kit Window and reads
the menu bar from the one command table. The browser's context menu is still
the hand-drawn tree menu on `main`, and its sibling rows (Copy, Paste) stay
there too. A move of that whole menu to the kit is a separate change.

**Considered.** A kit Confirm for the "Replace?" question. It needs a new
prompt kind in the shell. The question stays in the kit window's body, with
Replace and Cancel buttons. Rebuilding the tree context menu on the kit
`Menu` in this PR: dropped, because it changes every row of a menu that this
feature does not own.
