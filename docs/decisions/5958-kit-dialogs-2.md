## #5958 - The Post dialog on the kit Window (part 2)

Decision taken unattended (owner decision of 6 Dec 2026: CamCraft conforms to SolidCraft).

Chosen: the Post dialog draws through the kit `Window` (`solidcraft_ui_kit::Window`), with only CamCraft's tabs, fields and options inside. The kit supplies the title row, the close button and the footer. Behaviour and commands are as before: Post... and Apply queue `ApplyPostDialog`, Cancel closes.

Deviations from the old frame:
- Footer buttons are the kit's: Post... (primary, right), Cancel, Apply (left of them). The old action bar's hover hints ("Apply settings and write the NC program", "Save post settings to this document as one undo step") are gone: the kit footer takes labels only.
- Enter belongs to the fields (`Window::fields`): it never picks Post or Apply, with a field focused or not. (The old action bar had no Enter path either; the kit's default would have answered Enter with the primary, so `fields` keeps the old behaviour.) Escape and the header close are Cancel and queue nothing. Tests: `post_dialog_keys_tests`.
- The window has the kit's fixed width and is not resizable; it is movable. Its body scrolls under a fixed footer (before, a resizable window with its own scroll area).
- The close button's accessible name is the untranslated key `ui.close` at the pinned rev (the same gap as in 5958-kit-dialogs). The kit's text catalog is not installed here: CamCraft has no catalog of its own, and installing the kit's would need its locale data. It stays a named kit gap to propose to SolidCraft; the proposal is not filed yet.
- The tab row and the scope line are in the scrolled body, not above it. The refusal line (a bad program number, an Agie job name, a per-operation refusal) stands in the footer's left slot, which the kit pins under the body, so a refusal is on screen whatever the body's scroll. The window is 640 points wide at the default card width (was 560) so that line has room. Test: `a_refusal_stays_visible_while_the_body_is_scrolled`.
- The window id (`Id::unique("post-dialog")`) is the same every frame (it hashes its source), so the body keeps its scroll offset between frames. Test: `the_body_keeps_its_scroll_offset_between_frames`.

Not moved: the tool library window. A first try on the kit `Window` (fixed page height inside the kit body, header close of the kit) was dropped: 20 existing tool library tests failed because the widgets inside the editor's inner scroll areas (Apply body, Apply stack, the Add component and Add material menus, the holder rail rows) no longer take clicks, and the old window grew with its content while the kit window is fixed in size. It needs a proposal to SolidCraft first (a kit window that is resizable and holds a page with its own panels and scroll areas) or a re-dispatch with more effort. The tool library keeps its frame until then; #5958 stays open for it.

Dropped: a local look-alike frame; the hover hints on the footer buttons.

Cost to change later: small for the Post dialog (one file, `post_dialog.rs`).
