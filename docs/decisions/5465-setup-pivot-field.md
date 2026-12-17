## #5465 - The setup's WCS origin from the rotary pivot on the setup page

**What was decided.** The setup's rotary section (the Machine page, in the
Machines window, under the rotary centerline rows) has rows for
`SetupDef::wcs_from_pivot`:

- Not stated is shown as its own state: the line "WCS origin from the
  rotary pivot: not stated". Where the swing checks judge the machine's
  rotary (the same test the post uses, `swing_pivot::needed`), the line is
  in the error colour, with the hint that the post refuses the rotary
  program until the figure is stated. Elsewhere the line is weak, and it
  says that the post does not ask for the figure.
- A check box states the figure or clears it, as the nose-to-axis and
  trunnion rows do. Ticking it states [0, 0, 0], and the page then says
  "X 0, Y 0, Z 0: the WCS origin sits on the pivot." Clearing it sends
  the same `SetSetupWcsFromPivot` with `None`. Each X, Y or Z that the field
  commits is one undoable `SetSetupWcsFromPivot`.
- Text that is no finite number (`inf`, `NaN`, `1e400`) is refused by the
  kit number field with its own line: "Enter a finite number; previous
  value kept." A finite figure that the command would refuse (past
  `MAX_COORD_MM`, 100000 mm) is refused at the page, and nothing is
  queued. The page states the limit in the document unit ("within
  ±3937.01 in" in an inch document), not the command's mm text with the
  figure in mm.
- One drag, one typed number or one arrow step is one command and one
  undo step. The X/Y/Z rows hold the nose row's draft rule in a shared
  `xyz_rows.rs`: a draft in `ui.data` while the field is dragged or
  focused, and one commit when the drag stops or on a commit without
  focus (Enter, Tab). An arrow step commits at once, because the seam
  field writes a step while it has focus; held as a draft, it would be
  dropped on Enter. The nose row had that fault on main and takes the
  same one-line fix. A field that is neither focused nor dragged holds no
  draft (#5268), so a figure written by a command (MCP, undo) shows at
  once. The drafts are keyed per setup. The trunnion mount's
  pivot and work-datum rows (#3592) use the same helper. They had the same
  fault on main: one drag sent one `SetupTrunnion` per frame.
- The caption, the check box and the fields have hover help that says what
  the figure is: the WCS origin less a point on the rotary's line, in mm
  along the document axes, shown in the document unit, and [0, 0, 0] when
  the origin sits on the pivot.

**Why.** Since #6522 the post refuses a rotary setup that states no figure
(`rotary pivot not stated`). Before this PR, a user of the UI could not set
the figure: only MCP or an edit of the project file could set it. The check
box and the X/Y/Z rows are the kit's existing pattern for an optional
figure on this page (the nose-to-axis figure, #821, and the trunnion
mount, #3592). The kit number field has no empty state, so "empty" is the
unticked box with the not-stated line in place of the fields.

**Considered and dropped.**

- Three text fields that are empty while nothing is stated. That would
  need a raw text field outside the form seam, and a rule for a triple
  with only one or two coordinates typed. The check box states the whole
  triple at once.
- A separate "the origin is on the pivot" button. The check box already
  states [0, 0, 0] in one click and the page says so in words, so a second
  control would do the same thing.
- Seeding the figure from the stock or the WCS. Any seed other than zero
  would be a guess that the user did not make. Zero is the case the
  shipped examples use (G54 on the A centreline), and the page names it.

- The post's not-stated refusal now leads with the place to fix it, so a
  status toast that is cut short still says where: "rotary pivot not
  stated: setup Setup1 - state its WCS origin from the rotary pivot on the
  setup's Machine page (or set_setup_wcs_from_pivot) ...".

**Cost to change later.** The rows are one module
(`crates/ui/src/egui_app/setup_rotary_pivot.rs`) over the existing command,
with the shared `xyz_rows.rs`.
A different control changes that module and its tests only.
