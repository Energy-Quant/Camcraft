## #5958 - The tool library on the kit Window (part 3)

Decision taken unattended (owner decision of 6 Dec 2026: CamCraft conforms to SolidCraft).

Chosen: the tool library window draws through the kit `Window` (`solidcraft_ui_kit::Window::show_with_left`). The kit draws the card, the title row with its close button, the body and the footer band. CamCraft draws inside them: the header row (the way back, the name, the Cutting tools | Holders tabs) and the page in the body, and the footer row (the hint and the page's buttons) in the footer's left slot. The kit window has no action of its own (`actions("", "", None)`). Code: `tool_library_dialog/window.rs`.

Why part 2 failed: the kit window draws its body and its footer in the kit's control style, where a button or a row is 28 points high (CamCraft's are 18). The tool library's page is a dense editor whose columns and inner scroll areas have fixed heights, so in the kit's style it outgrew them: the Add component and Add material menus, Apply stack, the holder rail rows and the footer's Apply lay below the visible part of their scroll areas, where egui gives no clicks. A measure of one test frame (1600 x 1400 points) shows it: the Add component menu stood at y 807 in the old window and at y 1081 in the kit window, a built-in holder rail row at y 853 and at y 1227.

The fix:
- The page and the footer row keep CamCraft's own style inside the kit window (`window::host_style`), as they had in the old window. The kit still draws the card, the title row and the footer band in its own style. This is a kit gap: the kit has no dense window body (its density choice is for tables only), so a body of fixed-height columns and scroll areas grows out of them in the kit's rows. The gap is tracked in #6159 (gap 2, "dense window body"), as a proposal to SolidCraft. The local style and the page height below are the documented workaround until SolidCraft has a dense body; then they go.
- The page has a height of its own (part of the same workaround): the old window's default height (70 % of the screen, at least 320 points) less the old footer row (`window::page_height`), so the editor's columns and inner scroll areas keep the room that they had.
- The card opens at 15 % of the screen, or higher if the card would not fit under that line, so the whole card is on the screen.
- The width is the old width (`width`) plus the 1-point hairline on each side, in kit card units (`Window::cards`).

Behaviour:
- The kit title row's close closes the window, as the old "×" did. Escape and Enter are the page's, as before: the kit window has no buttons of its own and the window ignores the kit's answer, so neither key closes the window or confirms anything (Escape still clears the search box), and the kit consumes neither key.
- The footer buttons, their hover texts and their enabled states are unchanged. The tool editor's refusal line stands under the page (the kit's footer band holds one row); it is the same `error_text` line as before.
- The close button reads SolidCraft's own word "Close" (`ui.close`, as in the kit's test catalog) from the one kit text catalog, `layout/kit_text.rs`. The view compass's catalog moved into the same list, because the kit keeps only the first list that a process installs. The Post dialog's close button now reads the same word (it read the raw id `ui.close`). A test pins one install place and a word for each listed id.

Deviations from the old frame:
- The title "Tool library" shows in the kit's title row, and the header row under it keeps the face's title (the name of the open tool, holder or component, or "Tool library" on a list page).
- The close button's hover text ("close the tool library; an unapplied draft is dropped") is gone: the kit's close takes its word only. Its AccessKit name is "Close" (was "Close the tool library"). On a list page the footer's Close has the same word; the tests tell the two apart by their place (the title row is the card's top band).
- The window is not resizable (the old one was); it is movable.

Tests: every tool library test passes. Five test files change, with the same intent: `page_layout_tool_library.rs` finds the close button at the end of the kit's title row (it ended the header row) and tells it from the footer's Close by place, `tool_library_frame.rs` does the same and gets a test at 1280 x 600 (the card stays on the screen; Duplicate, Cancel and Apply stay in the card with a live pointer target; `page_height` and its floor), `post_dialog_keys_tests.rs` clicks the close button by its word, and the two harnesses that draw the tool library window alone (`ball_corner_tests.rs`, `tap_hand_tests.rs`) install the theme first, as the app does, because the kit title row draws in the kit's faces.

Dropped: a local look-alike frame; the kit footer's own buttons (they take labels only, without the hover texts and the disabled reasons that the tool library's buttons give).

`kit_text.rs` is not on main yet: open PRs #6026 and #6058 create it too. The landing order is #6026, then #6058, then this PR; each later PR merges its ids into the one list. This PR adds only `ui.close` (and the view compass's id, which moves here from `viewport_hud.rs`), and `every_kit_id_we_draw_reads_as_a_word` covers them.

Cost to change later: small (`tool_library_dialog/window.rs`, `frame.rs`, `layout/kit_text.rs`).
