## #6869 - Rotate avoid_spec in WcsYaw::enter and restore in SavedS

**What was decided.** Rotate `avoid_spec` (`AvoidSpec` triangles and edge endpoints) into `W_gen` inside `WcsYaw::enter` using `avoid::transform_spec`, and save/restore the original Setup `S` `avoid_spec` in `SavedS`. Remove the per-operation back-rotation from `avoid::finish_centre_area` (`3D Finish`), pass `WcsYaw` into `predrilled_typed::clear_of_avoid` so Setup `S` typed entry points map into `W_gen` before checking the keep-out, build `avoid_spec` before `WcsYaw::enter` in `corner_relief_sim::zones_for_op`, and strip any `"; remaining path stays clear"` clause if post-exit `verify_avoid` still reports a violation.

**Why.** Every upright 3-axis milling operation covered by `WcsYaw::op_applies` plans inside `W_gen` and runs post-generation checks (`protect_path`, `route_links`, `verify_avoid`) in Setup `S`. Rotating `avoid_spec` once on entry and restoring it on exit keeps `Face`, `2D Contour`, `2D Pocket`, `2D Adaptive`, `2D Offset`, `3D Pocket`, `3D Finish`, `Engrave`, `corner_relief`, and `predrilled_typed` consistent with `material`, `stock_facets`, `area`, and `params`.

**What was considered and dropped.** Rotating `keepout_region` per operation arm (the local workaround merged in PR #6861 for `Face`). That leaves `route_links` inside `W_gen`, `corner_relief`, `3D Pocket`, `Engrave`, and future arms fragile and duplicates frame-carry logic.

**Stacking note (PR #6861).** PR #6861 (#3527) merged into `main` with a local `yw.enter_region(&ko)?` call inside the `OpParams::Face` arm of `crates/app/src/operation/generate.rs`. This PR removes that per-arm `enter_region` call (and the unused `WcsYaw::enter_region` helper) so `Face` does not rotate the keep-out twice.

**What it would cost to change later.** Low. `SavedS::avoid_spec` and `avoid::transform_spec` are internal to `crates/app/src/operation/`.
