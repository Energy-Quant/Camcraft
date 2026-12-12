## #2909 - A crack inside a STEP sheet is named; a partial mesh that names no face is refused

**Decided (unattended).**

- **A sheet with a crack between two of its own faces gets a note, not a
  refusal.** `machining_mesh_open::sheet_mesh` reads its welded mesh once
  more (`machining_mesh_open/inner_gap.rs`). An open side of one face whose
  midpoint lies within the reach of an open side of a different face is
  part of a crack inside the sheet. To count, the midpoint's foot must
  fall strictly inside the other side, and the two sides must be close to
  parallel (|cos| >= 0.9). Each face pair counts once, whichever side
  found it. The sheet gets one report note, and the importer shows it as
  `STEP sheet #<item>: open sides inside the sheet: the free edges of
  face 1 and face 2 (0.050 mm apart) run side by side within 0.100 mm,
  not stitched (a crack in the mesh)`. It names at most 8 pairs, then
  "and N more face pair(s)". Why: the issue allows a note or a refusal. A
  sheet already lands as an open model, and a refusal would stop sheets
  that import today. Dropped: a refusal by name.
- **The reach is `max(0.1 mm, 4 * tol_mm)`.** `tol_mm` is the tolerance
  that `sheet_mesh` is called with: the importer's chord
  (`crates/geometry/src/step.rs`, `sheet_mesh(&sheet.record, chord, &stop)`),
  the same value the sheet is meshed at. Two polylines of one curve each
  lie within the chord of it, so 4 * chord still finds a crack of no real
  width that the exact-position weld left open. 0.1 mm is the least reach.
  Dropped: a reach from the file's stated tolerance (sheets carry no
  edge-gap cap of their own).
- **The test runs in both directions.** Each open side takes the role of A
  in turn. Where the two faces split the crack at different points, one
  direction's foot can land on an end of the other side, which the strict
  (0,1) test leaves out. The other direction still finds the pair.
- **The grid does not depend on the longest side.** The cell size is the
  reach. Each open side is sampled at most one cell apart, and each sample
  puts the side into its cell, so a long rim side never makes one coarse
  cell. A query reads the 5x5x5 block around the midpoint's cell: a
  sample of a side within reach lies within 1.5 cells of the midpoint. A
  sheet whose sampled entries would pass 4,000,000 is not checked. It gets
  a note instead ("the free edges of the sheet were not checked for gaps
  between its faces: ..."), so nothing is skipped without a word. The
  import's cancel token is read once for each 65,536 pair tests and grid
  inserts, and stops with `MeshRefusal::TimedOut("checking sheet gaps")`.
  A dense cluster of open sides can still cost pair tests quadratic in
  that cluster; the cancel cadence bounds the time.
  Dropped: a cell size from the longest side (one long side made all cells
  coarse, so the pass became quadratic).
- **Sides shorter than 1e-9 mm are skipped** before the parallel test and
  the foot division: they have no direction, and no length to divide by.
- **A partial mesh that names no left-out face is refused by name.**
  `partial_mesh` is called only after the strict mesh refused a face left
  out (`crates/geometry/src/step.rs`, the `FaceLeftOut if keep_open` arm,
  is the one caller outside tests). If it then leaves out no face, the two
  passes disagree, and the missing faces cannot be named. It now returns
  `MeshRefusal::Planner("the partial mesh left out no face, though the
  strict mesh left one out: the missing faces cannot be named")`. The
  importer maps that to `<solid> could not be tessellated: ... - re-export
  the model, or import an STL`. Why: Prime Directive (no model lands with
  a hole it cannot name), and `step.rs` is at its size limit. Dropped: a
  hole line that says "no face was named" (the model would still land
  without the reason for its hole).

- **The fixture has its own folder.** `testdata/models/sheet_gap/sheet_inner_gap.step`
  is named in the STEP bench's `OTHER_BENCH_DIRS` (`crates/kernel/tests/step_agreement.rs`),
  as `edge_gap` is. The tests of this change pin it (kernel `machining_mesh_open`,
  geometry `step_sheet_inner_gap`). Dropped: a row in `step_agreement/rows.rs`. That
  file is past 400 lines and must not grow, and its row is for solids that both
  importers judge, while this file is a sheet made for one law.

**What this leaves out.**
- Sheets still skip `build_record` (`solidcore_step.rs`). They get no heal,
  no integrity (topology) check and no vertex-gap check.
- A gap wider than the reach gets no note.
- A gap between faces whose free sides are not close to parallel, or where
  no midpoint's foot falls inside the other side, gets no note.
- `StepMesh::open` stays `None` for a sheet: a sheet still lands as a whole
  model with open sides, as before.
- The item-2 mapping in `step.rs` (from the `Planner` refusal to the named
  whole-file refusal) is read, not driven by a test. No real file makes
  the strict and the partial mesh disagree. The pin is at the kernel
  (`partial_mesh` on the whole `box.step` solid).
- The "not checked" note at the entry cap has no test (a sheet with more
  than 4,000,000 sampled entries is too slow for the gate).

**Cost to change later.** The reach, the parallel limit, the cap and the
cancel cadence are constants in `inner_gap.rs`. Turning the note into a
refusal is a change in `sheet_mesh` only. Import notes are not saved in the
project file (`ImportModel::notes`: "Not part of the document"), so a
changed note changes no saved content.
