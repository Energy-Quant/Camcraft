## #5613 - New Drill operations default `top_z` (R plane) to 2 mm above the model top and note on-top R planes

**What was decided.**

1. A newly seeded `Drill` operation defaults `top_z` (its cycle R plane) to
   `Height::of(HeightReference::TopOfModel, drilling::DEFAULT_R_CLEARANCE)`
   with `DEFAULT_R_CLEARANCE = 2.0` mm, applied in `retype_params` whenever
   the source params carry no `top_z` (`seed_params`, UI `quick_params`,
   MCP `add_operation`, `add_hole_pattern` which maps `TopOfModel` to
   `TopOfStock + 2.0`, and `list_operation_types`). Retyping from a depth
   operation that already has a `top_z` still carries that plane.
2. Only `Drill` changes; `Bore` and `Thread` keep `TopOfModel + 0`.
3. Generating an axial `Drill` whose R plane sits within `1e-3` mm of a
   hole's material top emits an advisory path note (`R plane on hole top:`)
   that mentions tap run-in for `Tap` / `FloatingTap` cycles, without
   refusing generation or posting. If uncut raw stock above the hole
   triggered the note, earlier generated operations in the setup are
   credited lazily before keeping the note.
4. `list_operation_types` adds a `description` on `drill`'s `top_z` field
   and a kind `note`, `add_operation` and `edit_operation` schemas state
   that `top_z` is the drilling cycle R plane, and the 2D Operations and
   MCP guides document both the 2 mm default and the note.

**Why.**

- `2.0` mm is inside the 2 to 5 mm range that #5613 asks for, matches the
  repo's existing catalog examples and drilling tests, stays well below
  the default retract (`+10` mm) and clearance (`+25` mm) planes, and
  gives an M6x1.0 tap two pitches of run-in without excess air cutting.
- Keeping `top_z` as the R plane rather than adding a new gap field avoids
  `.camproj` schema and migration churn, preserves saved projects' exact
  `top_z`, and matches the existing UI label ("R plane (feed starts here)").
- Emitting an advisory note instead of a refusal preserves compatibility
  with `drill_rplane.rs` (`an_r_plane_at_the_stock_top_still_posts_canned_and_expanded`)
  and shops that intentionally set R on the face, while making `R0.`
  visible in generation results.

**Considered and dropped.**

- Setting the default to `5.0` mm: adds unnecessary air-feed travel on
  small drills when `2.0` mm already matches the repo's examples and
  gives two pitches of tap run-in.
- Adding a separate `r_clearance` / `r_gap` parameter on `OpParams::Drill`:
  duplicates `top_z`, requires `.camproj` DTO changes and UI widgets, and
  splits the R plane across two fields.
- Changing `Carried::of` for all operations: would wrongly shift `top_z`
  for `Pocket`, `Contour`, `Bore`, and `Thread`.

**Cost to change later.**

- Low: changing `DEFAULT_R_CLEARANCE` is a single constant in
  `crates/motion/src/drilling/hole.rs`, plus updating the doc strings and
  the committed Haas golden `crates/app/tests/golden/nc/haas/drill_default_r_plane.nc`.
