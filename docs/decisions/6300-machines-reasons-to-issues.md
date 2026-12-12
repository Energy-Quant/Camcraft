## #6300 - Machines pane and machine editor: reasons go to the Issues card (group B, first slice)

**Decided.** The Machines pane and its file editor show a state word and
"See Issues". The reasons are rows of the Issues card
(`issues_card/machine_reasons.rs`), read at draw time from state that the
pane already holds: the refusals of the selected catalogue entry, the last
open error (`MachinesPane::open_error`, one entry at most), and the editor's
cached refusals and save error (`MachineFileEditor::reasons`, `save_error`).

**Why.** Owner rule on #6176: rows, panes and pages show only a state word;
every reason goes to the Issues card.

**Kept as it is.** The per-field refusal line under a field of the editor is
the one short typing-error line that the owner allowed. "Already this setup's
machine" is a state, not a refusal, and keeps its words. The verdict line
("Validation: N refusals - save blocked") is a state word with a count.

**Dropped.** A new `Fix` variant for these rows: the existing "Choose machine"
fix opens the Machine page, which is where the user picks another machine.
The row key now holds the cause, because one machine can give several rows.

**Cost to change.** Small: one file of rows and four short edits in the pane
and the editor. The caches are bounded (replaced each frame, dropped with the
editor, cleared on a catalogue re-read).

## Review round (pre-review of #6312)

- **Rule quote.** Owner on #6176: "the row should just say something is blocked. All the actual error messages go into the issues card" (https://github.com/NeoTech/Camcraft/issues/6176#issuecomment-7513185766). "See Issues" is a pointer with no reason, so it fits. The one allowed editor line is for a value typed now (https://github.com/NeoTech/Camcraft/issues/6176#issuecomment-7557175742).
- **Typed values only.** A field of the editor keeps its refusal line only when the user typed into it in this editor (`MachineFileEditor::typed`). A refusal of a value that the file already held shows "Refused - see Issues". Not covered: the axis-chain rows, which still show their refusals; a later slice.
- **Viewed is no issue.** The Issues rows of the pane exist only for the machine in use (mounted), the file that did not open, and the draft in the editor. A refused file that is only selected raises no row; its pane says "Edit machine shows each refusal in Issues" and "Cannot assign - fails validation".
- **Row key.** `IssueRow::key` is `fix:subject:cause`. #6295 makes the shared key function; this merges onto it.
