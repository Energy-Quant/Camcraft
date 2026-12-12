## #4209 - The viewport line colours are rows of a line-ink table that stays ours

**What was decided.** The plain-number viewport line colours move into one
named table, `egui_app::theme::LineInks` (`crates/ui/src/egui_app/theme/line_inks.rs`),
next to the verdict palettes. The table has a dark-ground set
(`DARK_GROUND`) and a light-ground set (`LIGHT_GROUND`, #698), and
`LineInks::for_ground(light)` selects one. No theme-file key sets a row.
An old const that a draw site still reads keeps its name and now reads its
row. A const that only tests read after the move (`REGION_RGB`, `CUT_RGB`,
`PICK_RGB`, `HOVER_RGB`, `FEED_RGB`, `RAPID_RGB`, `PLUNGE_RGB`) is removed:
its draw sites already read `overlay(...)` or the palette, and the tests
read the row. Each draw site reads the same value. A second scan of the colour guard refuses a new
plain-number colour array outside the token tables.

| Const (file) | Decision | Row | Reason |
|---|---|---|---|
| `VIEWPORT_BG` (interact.rs) | table row, kept | `grid_fade` | The live clear colour already reads the `viewport` token (viewport/render.rs). This const is only the colour that the grid fades to at its rim. To remove it and fade to the `viewport` token would change the grid values on each theme, so it is kept. |
| `GRID_MINOR`, `GRID_MAJOR` (interact.rs) | table rows | `grid_minor`, `grid_major` | No `Tokens` field is a grid ink. A token would move the value (see below). |
| `REGION_RGB`, `CUT_RGB`, `PICK_RGB` (interact.rs) | table rows, both grounds; consts removed | `region`, `cut`, `pick` | The light arms of `overlay_ink` are the light rows. The draw sites read `overlay(...)`; only tests read the consts. |
| `RETRACT_RGB` (interact.rs) | table row, both grounds; const kept | `retract` | `radial_view.rs` reads the const. |
| `CLEARANCE_RGB` (interact.rs) | table row | `clearance` | No light value today. |
| `FEED_RGB`, `RAPID_RGB`, `PLUNGE_RGB` (interact.rs) | verdict palette rows; consts removed | `Semantic::OFF.feed/rapid/plunge` | The issue names them as part of the verdict palettes. The numbers now live in `Semantic::OFF`. The draw site (`path_lines.rs`) reads the palette. |
| `SKETCH_RGB`, `OPEN_END_RGB` (sketch_overlay.rs) | table rows | `sketch`, `open_end` | |
| `ENVELOPE_RGB` (work_envelope.rs) | table row | `envelope` | |
| `HOVER_RGB` (boundary_viz.rs) | table row, both grounds; const removed | `hover` | |
| `PICK_RGB8` (align_pick_viz.rs) | table row | `pick8` (`[u8; 3]`) | It is 0..255 for the egui painter. It is `[184, 112, 219]`; `PICK_RGB` times 255 is `[183.6, 112.2, 219.3]`, so the two rows stay apart to keep each value. |
| `EDGE_DARK`, `EDGE_WIRE` (colorvision.rs) | table rows | `edge_dark`, `edge_wire` | Inputs of the colour-vision gate: they stay ours, as the verdict palettes do. |
| `EDGE_WIRE_LIGHT` (ground_ink.rs) | table row, removed as a const | `LIGHT_GROUND.edge_wire` | `wire_ink` reads the table. |
| `overlay_ink` light arms and the `RowHover` literals (ground_ink.rs) | table rows | `LIGHT_GROUND.*`, `row_hover` | `overlay_ink` reads the table. |

**Why not `Tokens` fields.** A `Tokens` column holds 8-bit `Color32`
values. These inks are display floats for the GPU, and 8 bits cannot hold
most of them exactly (0.95 is 242.25 / 255; 0.35 is 89.25 / 255). A token
would move each value by up to half a step, and the issue requires that no
colour changes. A theme-file key for a line ink would also be a new
feature: each key would need the colour-vision gate and the 3:1 check of
#698 against a ground that the file can change. The issue permits a named
table that stays ours, and the verdict palettes (#1120) are the precedent.

**The guard.** `colour_scan::count_arrays` counts a binding or a const
declared as `[f32; 3|4]` or `[u8; 3|4]` and set to numbers in place.
`colour_literals::no_plain_number_colour_array_outside_the_token_tables`
walks `crates/ui/src` (test files excepted) and refuses each such array
outside the two table files. `ALLOWED_ARRAYS` is empty. `[f64; 3]` is a
point or a vector and does not count. An untyped array (`[0.7, 0.3, 0.0]`
in a match arm) and a table of tuples are still not seen: a scan for them
cannot tell a colour from a point without false hits. The one other array
that the scan found (a test colour in `path_arrows.rs`) now reads
`Semantic::OFF.arrow`, which has the same value.

**Considered and dropped.**
- `Tokens` fields for each ink: changes values (8-bit), see above.
- Remove `VIEWPORT_BG` and fade the grid to the live `viewport` token:
  changes the grid on each theme. This is a behaviour change, so it is not
  in this refactor. Today the grid on a light viewport keeps the dark grid
  inks and fades to the dark ground. A light-ground grid set is new work.
- A light-ground row for each ink: only the inks that had a light value
  before have one; each other light row is the dark row.

**Cost to change later.** A row can become a `Tokens` field when a theme
key for it is wanted and a value change is accepted. Each draw site reads
the row through its old const or through `overlay_ink` / `wire_ink`, so
the change is in the table and in the consts only.
