## #6849 - Split and speed up the three slow app integration tests

**What was decided**

1. `crates/app/tests/offset_pass_start/outside_air_dive.rs`: split the `[OpType::Pocket, OpType::Adaptive2D]` loop into per-kind tests, kept the `104.5 x 98` fixture for the fast `Pocket` pair, and added a compact `36 x 30` multi-island plate (`small_plate_world`, `optimal_load = 0.20`) for `Adaptive2D` air-dive and larger-stock refusal tests.
2. `crates/app/tests/carried_stock_entry.rs`: split the default and `TrochoidReturn::Retract` trochoidal runs into separate tests using a `60 x 50` plate with a Ø22 bore (`faced_trochoidal_world`, `bottom_z = 2.0`), preserving multi-lane trochoidal (`8.0 mm > 2.2 * r = 6.6 mm`) and retract loop-return coverage while sharing `faced_plate_world`.
3. `crates/app/tests/shared_face_bodies.rs`: moved `the_sample_laid_flat_generates_3d_finish_and_pocket_with_no_gouge` to the release heavy lane (`#[ignore = "heavy lane ..."]`) with all assertions intact, and added a fast default-suite twin (`the_stacked_shared_wall_solids_generate_3d_finish_and_pocket_with_no_gouge`) using three centered stacked solids with shared walls so the quick gate still exercises `slice_bodies::union_section`, rest-aware `pocket3d`, `finish3d`, and `verify` no-gouge checks.

**Why**

On `sample_ap214.step`, `the_sample_laid_flat_generates_3d_finish_and_pocket_with_no_gouge` alone runs past 60 s in debug (`118-129 s` on a 32-core host, `310-640 s` in issue #6849 logs), so splitting `R1`/`S1`/`verify` would not bring it under 60 s across hosts without either dropping the full `sample_ap214.step` regression or shrinking the quick-gate fixture. Moving the full `sample_ap214.step` test to the heavy lane while keeping a fast shared-wall union twin in the default suite preserves both quick-gate coverage and full-model release verification. Similarly, `Adaptive2D` on the `104.5 x 98` plate took ~31 s even at `optimal_load = 0.25`, and `Adaptive2D (Trochoidal)` on the Ø40 bore ran ~30-90+ s per case on slower hosts; compact fixtures keep every assertion and safety law under ~12 s total per binary.

**What was considered and dropped**

- Splitting `the_sample_laid_flat_generates_3d_finish_and_pocket_with_no_gouge` without a smaller fixture or moving it without a quick-gate twin: dropped because `R1 + S1 + verify` on `sample_ap214.step` stays > 60 s in debug while dropping quick-gate coverage of `union_section` + `verify` would reduce PR-time safety coverage.
- Only increasing `optimal_load` on `plate_world` in `outside_air_dive.rs`: dropped because `Adaptive2D` still spent ~31 s on the `104.5 x 98` mesh even at `0.25`, risking > 60 s on slower debug hosts.

**Cost to change later**

Low and local to the three integration test files (`crates/app/tests/carried_stock_entry.rs`, `crates/app/tests/offset_pass_start/outside_air_dive.rs`, `crates/app/tests/shared_face_bodies.rs`). No library, motion, or geometry code changed.
