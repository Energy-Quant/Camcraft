## #7117 - 2D Contour tabs: ride over each tab on the same pass

**What was decided.**

- On a tabbed level of a closed 2D Contour, the link between two cuts is a ride (`contour_tab_ride`). The tool feeds up to 0.05 mm above the tab top (`TAB_RIDE_LIFT`) at the end of the cut before the tab. It follows the tool-centre ring at that height over the tab, then plunges at the start of the next cut (pecked by the same rule as the old dive).
- Only the first cut of the level keeps its lead-in, and only the last keeps its lead-out (`tab_bridge::ride_leads`).
- The tab fit (`fit_tabs`), the tab-against-other-cuts check (`tab_clear`) and the tab-band check (`tab_band`) measure the cuts without the dropped leads (`tab_bridge::tab_cuts`). A ridden tab therefore grows only where the ring turns, not for leads.
- The 'Do not touch' emitter (`contour_avoid_emit`) drops the same leads, because it reads the same fit. It keeps the hop as its link, because a keep-out band can trim the ring at the tab top.

**Why.**

- The issue's level stopped at each tab and retracted at the cut feed to the retract plane. It rapided to the next lead-in and pecked down again.
- The tab grew to make room for the lead-out and lead-in, so the wall was left uncut over about 13 mm instead of 6.35 mm.
- The ride is safe for this reason: `ContourParams::ring_levels` makes the tab top a level, so the same ring was cut whole there. The ride crosses only cleared air.

**Ride height: 0.05 mm over the tab top.** The tab top is set by the whole-ring level at that height, not by the ride, so the lift does not change the tab.

- A ride at exactly the tab top retraces that level's cut. Where the ring is an arc, the ride's arc and the level's arc are chorded from different starts. Their chords then cross at the same Z, and the verify crossing law names it (`wall_arc_ring`: `the_stay_down_ramp_falls_back_to_retract_by_name` and `the_wall_arc_stands_down_by_name_on_tabbed_levels` went red on the first head).
- Dropped: loosening the crossing law for retraces. That is a safety check of `sim`, outside this issue.
- Dropped: splitting the tab-top level at the tab windows so that the ride and the level share exact moves. That changes the level emission in `contour.rs`, which is at the 400-line limit.
- Cost: one more Z plane (tab top + 0.05) in the posted program. The tests that read levels (`contour_tab_height`, `contour_start`, `contour_tab_depth`) skip that plane as a link.

**Tab width measure (kept).** `tab_width` stays the narrowest neck of the tab: the distance between the cuts on its two sides, less the tool diameter (#2480, `ring::tab_window`). At a corner, the uncut length along the wall is longer than the neck.

- On the issue's boss, a ridden tab that spans a corner reads a 6.22 mm neck (the meter reads to 0.1 mm) and 9.43 mm along the wall.
- The 9.43 mm is the wall length that the neck law gives at that corner.
- Dropped: measuring `tab_width` along the wall. That would change every tab fit and the tab tests of #2480 and #2561.

**What stays as before.**

- The tab where a level starts and ends still holds that level's lead-in and lead-out, and keeps the growth they need. With a 3.175 mm linear lead its neck reads 8.04 mm, as on `main`.
- Dropped: splitting the keep at the seat so that every tab is ridden. A first try changed `tab_clear` (two touching cuts read as "another cut"), `tab_band` and 14 tests. Follow-up issue.
- A tab as tall as the cut has no tab-top level, so the ring was never cut whole at the tab top. There the old hop (`tab_window_dive`) still links the cuts.

**Stale caches (the #3704 law).** A scoped salt (`stamp_7117`) moves the stamp of each 2D Contour with tabs. Such a cache reads Stale once. Dropped: a bump of `GENERATOR_OUTPUT_VERSION`, which would churn every operation kind for a change to one kind's tabbed levels (the #6548 precedent).

**Moved files.**

- `examples/catalog/2d/contour-tabs` (`.nc`, `.camproj`, README): rebuilt with `cargo xtask catalog --case 2d/contour-tabs`. The Z0 level now rides three tabs. Each ridden tab is 14.0 mm on the tool centre (8 + 6). Before, those tabs were 16.87 mm, with a retract to Z11 and three pecks each.
- `examples/first-router-part.camproj` and `.nc`: saved again with `WRITE_GOLDEN=1` (`first_router_part`), and the program recorded again with `camcraft-cli process`. Three ridden tabs went from 20 mm to 14 mm on the tool centre, and their retracts and pecks are gone.
- `crates/motion/tests/golden/kernel_contour_outside_tabs.cl` (the #4153 old-planner baseline): written again with `WRITE_GOLDEN=1`. The tabbed level rides its tabs.

**Tests changed.**

- `contour_tab_entry` window readings: the windows after a tab now come down on the ring, 2.7 mm below the tab-top level, with the whole disc in its kerf. Before, they were pecked lead-in starts with a 2.5 mm crescent.
- `hop.rs`: the tabbed levels' rises are now just over the tab top (-15.3 + 0.05), not -14.3 or 12.0.
- `contour_tab_height.rs`, `contour_start.rs`, `contour_tab_depth.rs`: the level readers skip the ride plane (tab top + `TAB_RIDE_LIFT`).
- `machining2d.rs` (`tabs_hold_the_part_until_the_floor`, `contour_hop_stays_on_the_retract_plane_with_tabs`), `feed_start.rs` (the ride's descent starts just over the tab top, under the feed start), `plunge_depth_tab.rs` and `example_catalog.rs` (contour-tabs): each now reads the ride in place of the hop, the pecks and the per-tab lead-in.
- The 0.002 mm perpendicular-lead rim case can no longer occur, because no tab window has a lead-in. That test now asserts that no tabbed-level descent starts on the rim. Wear and control compensation refuse tabs, so they cannot carry that case.

**Cost to change later.** The ride is one link function and one lead filter. A seat split (all tabs ridden) would add to them without undoing them.
