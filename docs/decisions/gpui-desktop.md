## Native GPUI desktop workspace

**Decision:** Keep the native Linux GPUI 0.3 viewer in a separate Cargo workspace with its own lockfile. It depends on GPUI and gpui_platform 0.3, wgpu 31, glam, bytemuck, image, rfd, serde, serde_json and pollster. The existing egui camcraft-ui, CLI and web clients remain available for compatibility until parity.

**Why:** A single dependency graph conflicts: gpui_platform_web 0.3 requires unicode-properties =0.1.3 while epaint requires ^0.1.4; GPUI's ICU requirement is >=2.3 while Boa requires ~2.0. The viewer imports models itself because no caller can supply in-memory models. It uses the path dependency camcraft-geometry: mesh_read::stl::parse_file, obj::parse and step::parse, and Mesh facets, Triangle and Point3.

**Considered and dropped:** A shared workspace and lockfile cannot currently resolve those dependency constraints. Replacing the existing clients before parity would remove compatibility.

**Cost to change later:** Reuniting workspaces requires compatible dependency versions and regenerating the lockfile. The separate workspace maintains its own dependency resolution and build artifacts; changes to the path geometry dependency can require rebuilding the desktop and its dependents.

## Offline authoring in the fork

**Decision:** Reuse `camcraft-geometry` (`features_of_facets`, `face_rings`, `Region`) and add a desktop edge to `camcraft-tools` (`tools::catalog`, `holder_library::library`, `HSK_A63`, `HolderEntry`, `cutting::WorkMaterial`, `ToolMaterial`, `rpm_for`, `feed_for`). The laser adapter uses the MIT [Photon core](../../crates/desktop/photon-core/README.md) snapshot, native `Document`, `Editor`, I/O, stroke planner and controller preflight. The nested desktop workspace owns this edge, not the legacy editor.

**Why:** The operator changes the boundary, cutter, holder and material after import. There is no parent sending these values, and a file of precomputed poses cannot answer compatibility, feed and tool-centre queries. A shared process selector is not a common machine controller. Laser speeds stay in mm/s and spindle feeds in mm/min. The imported offline library has no transport.

**Considered and dropped:** Re-implementing the catalogs, loading a separate Iced window, depending on an absolute checkout, or flattening laser operations to mill moves. Each loses fidelity, portability or operator context. A verified shared application service is the next step for long-lived milling projects; the existing capture remains immutable.

**Cost to change later:** A tools or geometry change rebuilds its desktop consumers. A Photon refresh rebuilds `photon-cam` and the desktop and requires rechecking file compatibility, licenses, undo and preflight against that revision. No change to the main workspace lock is required. See the [fork design](../design/cam-workbench.ru.md).

## Ribbon and document boundaries

**Decision:** The ribbon works with one process per file: milling or turning in `.ccjob`, laser work in a separate `.photon`. Prepare changes transactionally: validate the candidate before replacing the active document. Desktop MCP exposes only an explicitly saved snapshot through `get_context`.

**Why:** Failed preparation leaves the current job intact. Unverified fixtures block milling passes. Neither a selected profile nor an offline preview verifies machine output, so the desktop refuses it.

**Considered and dropped:** A mixed-process file, in-place preparation and live MCP access to the editor.

**Cost to change later:** Combining processes would affect file compatibility and undo. Live MCP would require a new access model, and machine output would require independent verification.

## Linked milling inspection and fixture envelopes

**Decision:** Add the local `camcraft-cl` and `camcraft-sim` dependencies to the desktop workspace. Construct real `Move`s with `Move::new`, distinguish rapid, plunge and feed with `MoveKind`, and check the `Toolpath` with `Toolpath::is_chained`. Use `fixture::FixtureBox`, `cylinder_hits_box` for vertical motion (circular XY cross-section), and `band_hits_box` for other linear moves (conservatively expanded XY rectangle). Check separate cutter, shank and holder bands against boxes with finite coordinates bounded by `MAX_FIXTURE_DIM` (1,000,000 mm). Expand both ends of each Z band and its radius by the greater of 0.001 mm and twice `FIXTURE_HIT_TOL` to count near-contact. The holder envelope uses straight profile segments only; curved profiles are refused. This check covers the declared fixture boxes in the +Z draft only. It neither posts NC nor verifies the stock removal, machine envelope, controller or cycle time.

**Why:** Edits to the part, passes, fixture or tool assembly need a new result. A prebuilt recording has no moves for those edits. Linking only at clearance and checking the whole sweep catches obstacles that an endpoint-only check would miss. The renderer consumes separate working, plunge and rapid layers only after the plan succeeds.

**Considered and dropped:** Duplicating the CL and swept-box predicates in the desktop, checking just the endpoints, or treating a prebuilt recording as the result of an edited setup.

**Cost to change later:** The desktop lockfile now resolves both local crates and their transitive dependencies; changes can rebuild CL or simulation and their desktop consumers. The parent workspace lockfile is unchanged. Tilted tools, non-box fixtures and controller output would need separate validation.

## One-operation +Z stock inspection

**Decision:** Retain the checked `Toolpath` in the job, not in the project file. Replay a prefix on an independent solid blank using `camcraft_sim::stock_sim::Dexel::cut_chord` after validating the complete linear plunge/feed/retract program. Use a block-relative sampling lattice; shift the preview and tool coordinates to the selected local origin. Accept background results only for the matching live request.

**Why:** The nominal part may already contain holes. Starting from it would hide uncut stock. Render lines lose movement semantics and archived frames cannot represent the current setup.

**Considered and dropped:** Persisting generated stock or subtracting each path length times cutter width. Either can silently misstate the remaining volume after edits or overlapping cuts.

**Cost to change later:** This single height per cell is an estimate for one planar face. Tilted cutters, multiple setups, rest machining and a gouge verdict require separate models and tests.

## Comparing an operation with the imported model

**Decision:** Project the original triangles per body with `part_surface`, then merge upper heights. Compare at the selected CL step. Report positive and negative departures separately from material outside the projection. Colour limits are view settings, not tolerances for posting.

Keep estimates and colours at pitch `h`. Report absolute volume changes from that baseline in order: half pitch (`h/2`), then pitch `h` with sample centres shifted by `h/2` in both X and Y. Keep stock, WCS and CL unchanged. Clip cell areas to the stock boundary and warn about unknown area and below-nominal samples on any of the three grids.

Within a single horizontal face, check parallel edges with overlapping projections, including hole edges. Report the first gap below `h` with body and face numbers, or flag incomplete analysis if the search budget runs out.

**Why:** A step, a through opening and an unmeasured region need different responses. Per-body checks catch missed bodies. Volume changes show sensitivity, not an error bound. Agreement across three grids does not prove accuracy. The edge check is a heuristic, not a wall thickness measurement: it can miss curves, non-parallel segments, edges on different faces and cavities.

**Considered and dropped:** Using the selected face as the whole nominal, comparing raw stock volume to model volume, or reporting zero sampled gouge as acceptance.

**Cost to change later:** All three passes are bounded. Full cavity or undercut checks need a volumetric representation. Only one +Z operation is supported now. B3/F1.2 comes next: multiple operations need explicit stock transfer and invalidation downstream.

## One setup, ordered +Z operations (B3/F1.2)

**Decision:** Preserve v1 for ordinary single-operation files. Save an ordered v2 recipe list with stable IDs and selection. Only a contiguous prefix can have paths. A local edit invalidates its suffix; shared stock, profile or workholding changes invalidate the entire chain. Replay each checked predecessor with its own cutter on every sampling lattice, then apply the active prefix. Keep time local and report incremental removal separately from cumulative removal.

**Why:** Summing volumes counts overlaps twice. Copying the last display mesh would couple the calculation to rendering and to a single sampling phase. The shared top layer must not move when a different cutter preset is selected.

**Trade-off:** Replay is bounded per grid and may be refused. No rest-aware path generation, inter-operation links, tool-change motion, multi-setup transfer or machine certification is implied.
