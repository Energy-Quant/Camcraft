## #5961 - the start page on the SolidCraft kit's `start_page`

Decided unattended, on the owner rule of 6 Dec 2026: CamCraft conforms to
SolidCraft in all cases; a kit gap goes to SolidCraft as a proposal and no
local look-alike stays.

**A gone recent file.** The kit's `Recent` row has no missing or disabled
state. The row shows only the word "Missing" in its `when` field (the title
is the plain file name, no "(missing)" twin). A click still pushes
`OpenRecent`, which refuses by name in the bottom status strip
(`state.status`) and changes nothing; the test
`a_click_on_a_missing_recent_is_refused_by_name_and_opens_nothing` pins it.
The refusal text is not repeated on the page. Moving open refusals into the
Issues card is the scope of #6006. Dropped: a local greyed row (a look-alike
copy), and a click guard in `home.rs` (it would hide the refusal). Change
later: when the kit gets a missing state, set it from `RecentEntry::missing`.

**The tip of the day is the page's hint line.** The kit page has no slot for
a card, so the tip is one line, "Tip of the day: title. text". Its "Don't
show again" checkbox and the guide link stay in Help > Tips, which already
carries the checkbox. Dropped: a tile for the tip (it would be an action that
is not one). The line is built once for each day and platform and cached in
the egui context. A tips file that is not read gives the hint "Tips
unavailable" and one `diag_warn!`; the reason text stays out of the page.

**Empty Samples.** CamCraft has no sample projects, so the Samples section
has an empty list and an empty title. Dropped: showing the guide demo
projects (they exist only inside tests).

**Back row.** The template is "Back to {name}" with the project file name, or
"Untitled". Its key hint is Esc, and Escape closes the page like Back unless
Open's unsaved-changes prompt is up: then Escape is the prompt's Cancel
(`escape_with_the_unsaved_prompt_up_cancels_the_prompt_not_the_page`).

**Fallback hint.** With no tip (opted out, or busy generating) the hint reads
"Open a project or start a new one".

**Kept.** `browser_open.rs` and the Tips window stay: donate, the application
bar, the update notice and Help > Tips use them. Only the start-page drawing
and `start_tip` went, so the deleted code is far below the issue's estimate.
Two icon masters, `new` and `folder`, are CamCraft's own strokes for the tiles.
