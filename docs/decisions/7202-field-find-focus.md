## #7202 - A field search request stays until its field holds the focus

**What was decided.** The find-a-field request (`layout/field_find.rs`) is
no longer used up in the first frame that draws its row. It stays open
while the row asks for the focus, and ends in one of these ways:

- The control that claimed the focus (`field_ring::claim_focus` reports its
  id) still has the focus two frames after the claim. egui keeps a newly
  given focus for the frame it was given even when the widget is not drawn,
  so only the frame after that proves the focus held.
- 30 frames (`FRAME_LIMIT`, about half a second at 60 Hz) passed without
  that, while its operation page was drawn. The page then writes the status
  line `Field search: <field> did not take the focus`, and a `tracing`
  warning names the field.
- Another control has the focus after the claim: the user moved on. The
  request ends with no word and does not take the focus back.
- The operation page was not drawn for more than 3 frames (`PAGE_GAP`), or
  another operation's page is drawn: the user left the page. The request
  ends with no word when the next operation page is drawn.

The request belongs to a page: `op_page` calls `field_find::on_page` with its
operation before its rows, and only a row drawn in such a frame answers.

The row scrolls into view on each frame that it still asks for the focus.
The break-through test goes back to the standard 1366x768 window, and a new
pin runs the Drill case at 1280x720 and 1366x768.

**Why.** At 768 pt and lower the Break-through row of a Drill starts out of
view. The old request was taken in the first frame, the focus request did
not hold, and nothing asked again, so Enter did nothing (reproduced on
`main` 92c25cea9). A bounded wait keeps the one-slot design (nothing grows)
and gives a visible end, as the issue asks.

**Considered and dropped.**
- A longer fixed freshness window without a focus check: it would still
  lose the focus when the scroll takes more frames, and it ends silently.
- Wall-clock time in place of frames: the tests run frames, and egui's own
  scroll and focus rules are per frame.
- Setting the status for a held focus too: a focused field is its own
  feedback; only the failure needs words.
- A status line for a request that the user left behind: it would name a
  search on a later page that has nothing to do with it.
- A record of the last end that the page reads one frame later: the page
  itself now sees the limit, so there is no second slot to leak.

**Cost to change later.** Small: `FRAME_LIMIT`, `PAGE_GAP` and `HOLD_FRAMES` are
three constants in one file; the status text is one line in `op_page.rs`.
