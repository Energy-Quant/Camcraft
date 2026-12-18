## #7037 - the Post dialog says Ready only after the post hold passed

**Decided.** Both tabs of the Post dialog show one verification line: the
word and a count, for example "Verification: failed - 2 problems". The
verdict comes from one camcraft-app function, `posting::post_hold`
(`crates/app/src/posting_hold.rs`). It runs the post that the dialog runs
(`post_mounts` for one program, `post_per_op` for one file per operation,
chosen by the dialog's Output option) with the write step left out. So it
reads the checks of the hold: the gate (`preview::gate`), the engine's
warnings, the work-offset, tool-number, serves and lathe doors. A one-mount
Agie Wire EDM job posts through its own writer, so the hold runs
`agie::gate` for it (the same function the writer runs first). It is not a
copy of part of the hold. The counts in the line are approximate: the
hold's text is split at "; ", and one check can hold several items.

- `Ok(None)`: "passed". Only then does a row say Ready.
- `Ok(Some(line))`: "partial - N checks did not run". A check that did not
  run is never "passed". Rows say Generated. Post is not blocked.
- `Err(refusal)`: "failed - N problems", or "not run - N operations not
  generated" when an operation has no current toolpath.
- The dialog has changes that Post applies first (any input that differs
  from a freshly opened dialog): "not run - apply the changes to check
  them". Apply makes them the document's, and the line reads the hold again.
- An Agie Wire EDM job (one mount): `agie::gate` runs every check but the
  controller files and the job name: the machine, job and setup rules, the
  verification gate, the wire-condition and quality rules and the
  separation option. A refusal reads "failed". A clean job
  reads "partial", because the controller files and the job name are
  checked only when the job is written.

The reasons are not in the dialog (#6006, #6146, #6176). The hold's own
text is one Issues card row while the dialog is open, and "See Issues"
opens the card. The Operations tab no longer lists the post-options
problems: they are part of the hold's text.

**Why.** The old line read `program_ops` and `verification_report` only.
The hold refuses on more sources (a shared work offset from two placements,
a tool-number clash, a post that does not serve the machine, the engine's
warnings), so "Ready" could still show for a refused program. A not-judged
check showed as "passed" with a note.

**Dropped.**
- A function that takes the dialog's post and options and judges them
  before Apply. The dialog applies its edit to the document and then posts
  the document. A dry judgement of an unapplied edit needs the edit applied
  to a copy of the document, which does not exist. "Not run" until Apply is
  the honest answer.
- Showing the causes in the dialog: the owner rule puts them in the Issues
  card only.

**Cost to change.** Small. The hold is one function with a `write` flag on
the two existing post paths; the dialog's words are in `post_verdict.rs`.
The hold itself is not changed.
