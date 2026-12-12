## #6301 - Prompts and dialog footers keep the kit order, set in one place (slice 1)

**What was decided.** The decision prompts (`kit_prompt::ask`) and the
dialog footers (`kit_window::dialog`) keep the button order that the
SolidCraft kit draws: the confirm first in the reading and Tab order and
rightmost on the screen, Cancel at its left, the third (left) action last
and leftmost. This is the "OK / Cancel / Apply" order of the UI owner
decision (https://github.com/NeoTech/Camcraft/issues/6176#issuecomment-7558826365).
No CamCraft code sets an order: a prompt passes labels only. One test pin
(`kit_prompt::pin::assert_kit_order`) checks the order for every prompt,
and each prompt has one test that pins its order, Enter (answers nothing)
and Escape (cancels only the question). A destructive confirm gets the
name of what it changes through `kit_prompt::named` ("Delete Vise",
"Replace Vise"; several names give "Replace 2 entries").

**Why.** The kit already draws this order. Every prompt on main already
goes through the helpers, and no caller reorders labels, so no prompt
moves on the screen. The change is the single named place, the pins, and
the named destructive buttons of the fixture library.

**Dropped.** A CamCraft-side reorder of the kit footer: the owner chose the
kit order, and a reorder would put CamCraft against the kit. A bare
"Replace" / "Delete" in the fixture library confirms: the owner rule asks
for a named destructive button.

**Left for later (other open PRs own the files).** The "Overwrite" answer
of the file-changed prompt is not yet named with the file: its layout test
in `tests/page_layout_windows.rs` is changed by open PRs #6153, #6284 and
#6298. The saved cut recipe windows (`cut_recipe_dialog.rs`: Replace
prompt, red text to the Issues card, Rename and Delete buttons) wait for
#6153, which changes that file. This PR adds the library side now:
`cut_recipe::rename` and `cut_recipe::remove` and the MCP tools
`rename_cut_recipe` and `delete_cut_recipe`. A rename never replaces: a
name that another recipe has is refused by name (`Exists`), and the new
name is trimmed; an empty one is refused. Both are file edits with no
undo step, as Save is. The dialogs that draw their own buttons (audit
group E) are slice 2.

**Cost to change.** Low: the order is the kit's; the label helper and the
pin are one file each.
