## #6595 R0 - the check result of every shipped machine file is pinned

**Decided.** Before the machine file may state a machine-frame range (R1 of
the hand-over in #6595), one test pins what the position check
(`MachineCheck::check_path`, the `travel` band) and the span check
(`MachineCheck::check_span`, the `stroke`) say about every file in
`assets/machines/`. The test is
`every_shipped_machine_file_keeps_its_position_and_span_check_results`
(`crates/app/tests/machine/shipped_checks.rs`); its rows are in
`crates/app/tests/machine/shipped_checks_table.rs`.

- The probes are fixed by rule, per axis X, Y and Z of the file: a short
  move inside the band, one point 0.5 mm beyond each end of the band, a
  span 0.0001 mm under, at and over the stroke, and a half circle whose
  endpoints are inside the band and whose bulge is 0.5 mm beyond it. A
  file without a band or a stroke gets fixed stand-in numbers (the stroke,
  else 500 mm; the band width, else 100 mm), so that a check that starts
  to judge such a file turns the test red.
- The rows are written by hand. No tool writes them, and the test never
  rewrites them on a failure: it lists the changed rows, and a person edits
  the table and says why in the PR.
- The files are read with the app's reader (`camcraft_app::machine::parse_mch`,
  with the holder library), the reader that a loaded machine goes through.
  A file that the reader refuses is a row with its refusal.
- Two short texts keep the rows short: the fixed tail of the span note reads
  `<preset>`, and the "spans 0.000" note of an axis that a probe does not
  move is left out. Every other problem and note is kept as it is.
- The Sodick wire EDM files and the Agiecut file have their own named tests:
  the Sodick X band and stroke are judged at their ends, and the Agiecut
  (a stroke without a band) refuses a span and no position.

**Why.** R1 may only make the check stricter. That claim can be checked only
against a record of what the check says today, for every shipped file.

**Considered and dropped.** A golden file that a tool regenerates (the
hand-over forbids it: a silent rewrite hides a looser check), and the full
document pipeline per file (`check_document` on a world, as
`picomax_span.rs` does): 71 files times 21 probes would be slow, and the
pipeline adds nothing to the two checks that R1 touches.

**Cost to change later.** A change to a shipped file or to a check text is a
hand edit of the rows that it moves; the failure lists them.

**Not decided here.** The machine-frame range itself (R1) and the Picomax Z
range (R2).
