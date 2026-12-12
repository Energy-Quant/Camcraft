## #5955 - toasts and progress on SolidCraft's toast module

**Decided.** The messages that the shell showed in its own drawing now
show through the SolidCraft kit, over the view (`egui_app/view_notices`):

- The status message is a kit toast (`toast::show`) at the bottom right of
  the view. An ordinary message goes after 6 seconds (`NoticeLifetime`, the
  kit's countdown ring; the pointer on it pauses the count). A message that
  `status_alert::is_alert` reads as a refusal has the error dot and no
  lifetime; it stays until its close is clicked or the next status replaces
  it. A message that carries a warning ("warning:" or "WARNING", e.g. an
  interpenetration after a move, or a post whose stock was not judged) has
  no lifetime too. The same words written to the status again show again:
  `State::status` is a `StatusText`, whose every write (an assignment
  through `*status = ...`, `+=`, `push_str`, a `&mut String` handed on)
  goes through `DerefMut` and bumps a write serial; the toast keys on the
  words and the serial, so a repeated refusal is never silent. The status strip keeps its chips, the Report and Debug info doors,
  the MCP note and the "Regenerate all stale" button; its text line, its
  alert band and its "Copy message" menu are gone. A status longer than
  240 characters is cut in its toast, with the whole text on the hover of
  its words. While an import runs, an ordinary status toast does not show (the
  progress row says it), and the standing post refusal's own status
  ("post refused: <its reason>") does not show (its toast says it); a post
  refused for another reason shows.
- Each toast's words are an AccessKit label node over the toast's text
  (clear of its buttons and its close), with the whole text, because the
  kit toast paints its text only. A refusal on the status reads with the
  "! " marker that the strip's line had (#192).
- A refused post (the whole program, one file per machine and post, or one
  file per operation) is a kit toast with the error dot, no lifetime and no
  close. It goes only when a later post succeeds or the document is
  switched. Its Details button opens the kit's `Confirm` (danger tone) with
  the cause, the fix, the grouped findings, the whole gate report under
  "Gate report" and OK. OK ends the notice, never the refusal. Its whole
  text stays in the Issues card, whose "Show refusal" opens the notice
  again. The `egui::Window` "Post refused" is gone.
- The generation progress overlay (`gen_overlay.rs`, deleted) is a kit
  `progress_action` row in a card with the kit's toast surface at the top
  centre of the view, on its own layer, with its "Cancel generation"
  button. A running import has a second row, "Importing <file>", with the
  seconds and a "Cancel import" button. The card is at least 280 points
  wide and stays inside the window, so in a narrow view it reaches over
  the panels beside the view and its Cancel stays live.
- Cancel import (`State::cancel_import`) drops the running import and the
  queued ones, forgets a unit chosen for a dropped file, and writes "import
  of <file> cancelled - the document is unchanged". It sets the worker's
  stop flag: `ImportModel::within_in_stoppable` runs the read under
  `camcraft_geometry::with_user_stop`, and the import's watchdog cancels
  the kernel's token within 0.1 s, so a STEP or Solidcraft read stops at
  the kernel's next cancellation point. Parts of the kernel have no such
  point, and an STL or OBJ read has none: those run to their end. In every
  case the result has no receiver, so nothing lands in the document and no
  history entry is written. A document switch stops the worker the same
  way. Until a cancelled worker has ended, a new import waits ("waiting" on
  its row): one import worker at most.
- A failed import (the importer's error, a refused linked import, a
  refused update of a model in place, a name that a model group keeps, a
  lost worker) keeps `State::import_failure`. It is a "failed" row of the Issues
  card ("Import of <file> failed: <reason>. The document is unchanged.",
  fix "Show details") until an import lands or the document is switched,
  and it opens the kit's `Confirm` (warning tone) with the file, the reason
  and OK, as SolidCraft's `show_refusal` does for a failed import. The
  status still says "import refused: <reason>".
- The update notice is a kit toast with a "Release notes" button and a
  close; the close hides it for this session. The ribbon pill is gone.
- A press on a notice is never a viewport pick: the notices' rects of the
  last frame are kept in egui's memory, and the viewport's pointer law
  reads them (`view_notices::covers`).

**Why.** The owner's decision of 6 Dec 2026: conform to SolidCraft in all
cases. The owner's feedback of 7 Dec 2026: a long import shows kit progress
with a Cancel that changes nothing in the document, and a failed import goes
to the Issues card and to the kit's error notice with the details and OK.
The Prime Directive: a refusal never times out and never hides, so the
refusal toast has no lifetime and no close (the stricter reading of the
issue), and its text is in the Issues card.

**Dropped.**
- A close on the refusal toast that hides only the toast: it would let a
  refusal leave the view; dropped for the stricter reading.
- A toast for the generation progress (`Lead::Spinner`): the issue names
  `progress_action`, and SolidCraft's own file-load row uses it.
- Discard-only Cancel (the worker runs on): the owner asked that Cancel
  stops the import; the kernel's own cancellation token makes that
  possible for STEP and Solidcraft reads.
- A cancel point inside the STL and OBJ readers: they are streaming reads
  of one file; their result is discarded, and the next import waits for
  them.
- Keying the toast on the status string's buffer address: an allocator
  can hand a freed buffer back for the same words, and the repeat would be
  silent. The serial is exact.
- An activity sweep for a generation without a step count: the kit meter
  has none; it stays empty and the words give the step count.
- Kit text ids in `layout/kit_text.rs`: this change passes its words as
  plain text and asks no new kit id, so the one catalog is not touched.

**Limits.** A toast that does not fit the free part of the view is not
drawn (`toast::show` returns none): the refused post is drawn first, the
status next, the update last. A refused post is always in the Issues
card, and its pill counts it. The toasts have no Copy; a failure's whole
text is in the Issues card and in its notice.

**Gaps (proposals to SolidCraft).** The kit has no status bar component:
the chips stay as CamCraft's strip. The kit has no toast stack: CamCraft
stacks its toasts in one column itself.

**Cost to change.** The notices are in `egui_app/view_notices/`
(`progress_card.rs`, `toasts.rs`), `post_refusal.rs` and
`import_failure.rs`; the state is `State::post_refusal`,
`State::import_failure` and `State::cancel_import`; the user's Cancel of a
kernel read is `camcraft_geometry::with_user_stop` (`kernel_import.rs`).

## Size law and the import run (refresh, 8 Dec)

- The import run (`import_path`, `begin_import`, `poll_import`, `abandon_imports`) moved out of `state.rs` into `state_import_run.rs`: part 1 of #6166. Chosen so `state.rs` shrinks below its size on main instead of growing. Dropped: a separate sub-struct for the import fields (a wider change; the fields stay on `State`).
- The new notice layout tests (`page_layout_notices.rs`) and the Issues card notice tests (`issues_card/notices.rs`) are new small files under the existing suites, so no listed file grows.

