## #5958 - Confirm prompts on the kit Confirm

Decision taken unattended (owner decision of 6 Dec 2026: CamCraft conforms to SolidCraft).

Chosen: the unsaved, overwrite, STEP unit and DXF unit prompts draw through the kit `Confirm`, with only CamCraft's message inside. The kit's behaviour is taken as it is.

Deviations from the old prompts:
- Button order is the kit footer's: secondary left action, Cancel, primary on the right.
- Superseded on 8 Dec 2026 by the UI owner decision recorded at https://github.com/NeoTech/Camcraft/issues/6176#issuecomment-7513967657: a decision prompt has no default answer on Enter, so Enter answers nothing on all four prompts (#5958 part 4, `5958-kit-dialogs-4.md`). The rule of this PR was: Enter answers the primary. Overwrite: the primary is Save As, so Enter never overwrites. Unit prompts (STEP, DXF): Enter answers nothing, as before the PR; a unit is a safety choice (a wrong one scales the part by 25.4), so only a click on Millimeters or Inches picks it. Escape stays Cancel. (An earlier head of this PR made Enter pick Millimeters; the review of mkinney reversed that.)
- Only the topmost prompt takes keys. A prompt under another one sees no Enter, Escape or typed letter, so one Escape closes one prompt (#1256).
- Escape and the close button are Cancel. A click on the backdrop no longer cancels (the kit modal does not close on it).
- The kit close button's accessible name is the untranslated key `ui.close` at the pinned rev: a gap to report to SolidCraft.
- STEP unit questions queue (#3659); the next one is shown after the answered file's import has landed, so the fixture binding of one file never reaches the import of another.

Dropped: a local look-alike frame (no look-alike copy stays); Enter = Millimeters on the unit prompts.

Cost to change later: small. The prompts are one glue file (`kit_prompt.rs`) and four callers; Since part 4, Enter answers no prompt and the `Labels::enter` flag is gone.
