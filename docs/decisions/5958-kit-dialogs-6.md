# 5958 slice 6: the fixture library window and its confirms on the kit

Issue #5958, slice 6. Decisions taken without asking.

1. **The frame is the kit `Window` with a fixed footer (`kit_window::dialog`).** All six fixture
   dialogs (Save to library, Insert from library, Add fixture plate, Add
   built-in vise, Add accessory, Add profile fixture) share one frame. The
   kit title replaces the in-body heading of each dialog. Place, Insert, Save
   and Cancel, and the vise refusal's "Open the Stock page", are footer
   actions, so a long body never scrolls them away (#6191). Dropped: a second
   `egui::Modal`; the kit has no public modal form window (a gap for #6159).
2. **The window is no longer modal.** The old frame blocked the shell behind a
   backdrop. The kit window does not. There is one `fixture_lib` slot, so a
   second dialog replaces the first. Dropped: a local modal look-alike.
3. **Escape and the close button close the window.** Escape is taken only by
   the top window (`under_escape_rule`); it never reaches a window under a confirm.
4. **Replace and Delete are kit `Confirm` prompts** (`kit_prompt::ask`, new
   `Prompt::FixtureLibrary`). Enter answers nothing (#6176). Escape, Cancel and
   the close button drop only the question: the window and the library file
   stay. The old Replace "Cancel" closed the whole dialog and the old Delete
   "Keep" only dropped the question; both now drop the question only.
5. **`Labels.left` may be empty** (no secondary left action), so a two-button
   prompt uses the same helper. The four earlier prompts are unchanged.
6. **The layout test uses the fit rule** (`fit_rule::reachable_at_min_window`,
   1280 x 720), no pixel pins. The old top-to-bottom stack check of the
   modal is dropped with the modal.
