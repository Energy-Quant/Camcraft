//! #4055: the invariants of the path kernel's stage types, through the
//! public API only. A value of a public type is valid by construction: each
//! test builds the invalid cases and expects a named refusal. The K7 law
//! suite (#4027) joins this directory suite: one generic check for each law
//! (`l1_guide` .. `l7_move`, `link_rule`) over the stage traits, the kit
//! that runs a kind's planners (`kit`, `grid`), the stand-in planners that
//! prove each check (`standins`), and the registry of the 16 phase-1 kinds
//! (`registry`).
//!
//! Gate map: covers pathkernel::{boundary, boundary::corners, boundary::rays, distance, distance::branches, distance::fronts, distance::walls, frame, hairpin, hairpin::path, hairpin::fit, hairpin::check, verdict, region, region_build, region_check, region_chain, selection, guide, guide::choice, guide::rings, guide::parts, guide::rows, guide::spiral, guide::cover, guide::mark, guide::all, guide::medial, guide::trace, guide::helix, guide::lead, order, order::branch, order::side, order::chain, order::stage, load, load::limit, load::width, link, link::proof, link::route, link::approach, entry, entry::air, entry::column, entry::exit, entry::helix_exact, entry::hole, entry::material, entry::proof, entry::room, entry::seed, entry::stage, finish, finish::grid, finish::lap, finish::lead, finish::leave, fit, fit::arc, plan, recipe, recipe_spiral, recipe_spiral::carry}.
//! Provenance: our own design record, RECOMMENDED.md heading "#4024 - Path
//! kernel K0" (the laws as checks), and the delivery plan
//! docs/decisions/4325-path-kernel-delivery.md.

#[path = "laws/arc_fit.rs"]
mod arc_fit;
#[path = "laws/boundary_field.rs"]
mod boundary_field;
#[path = "laws/air_approach.rs"]
mod air_approach;
#[path = "laws/branch_order.rs"]
mod branch_order;
#[path = "laws/common.rs"]
mod common;
#[path = "laws/construction.rs"]
mod construction;
#[path = "laws/distance_field.rs"]
mod distance_field;
#[path = "laws/distance_gaps.rs"]
mod distance_gaps;
#[path = "laws/distance_grid.rs"]
mod distance_grid;
#[path = "laws/distance_refusals.rs"]
mod distance_refusals;
#[path = "laws/entry.rs"]
mod entry;
#[path = "laws/entry_stage.rs"]
mod entry_stage;
#[path = "laws/exit.rs"]
mod exit;
#[path = "laws/finish_lap.rs"]
mod finish_lap;
#[path = "laws/finish_refusals.rs"]
mod finish_refusals;
#[path = "laws/fit_refusals.rs"]
mod fit_refusals;
#[path = "laws/fixture_clearance.rs"]
mod fixture_clearance;
#[path = "laws/grid.rs"]
mod grid;
#[path = "laws/guide.rs"]
mod guide;
#[path = "laws/guide_guard.rs"]
mod guide_guard;
#[path = "laws/guide_helix.rs"]
mod guide_helix;
#[path = "laws/guide_kit.rs"]
mod guide_kit;
#[path = "laws/guide_laws.rs"]
mod guide_laws;
#[path = "laws/guide_medial.rs"]
mod guide_medial;
#[path = "laws/guide_parts.rs"]
mod guide_parts;
#[path = "laws/guide_rings.rs"]
mod guide_rings;
#[path = "laws/guide_rows.rs"]
mod guide_rows;
#[path = "laws/guide_trace.rs"]
mod guide_trace;
#[path = "laws/hairpin_kit.rs"]
mod hairpin_kit;
#[path = "laws/hairpin_refusals.rs"]
mod hairpin_refusals;
#[path = "laws/hairpin_t_room.rs"]
mod hairpin_t_room;
#[path = "laws/hairpin_turns.rs"]
mod hairpin_turns;
#[path = "laws/helix_entry.rs"]
mod helix_entry;
#[path = "laws/kit.rs"]
mod kit;
#[path = "laws/kit_geo.rs"]
mod kit_geo;
#[path = "laws/l1_guide.rs"]
mod l1_guide;
#[path = "laws/l2_sides.rs"]
mod l2_sides;
#[path = "laws/l3_order.rs"]
mod l3_order;
#[path = "laws/l4_fallback.rs"]
mod l4_fallback;
#[path = "laws/l5_entry.rs"]
mod l5_entry;
#[path = "laws/l6_load.rs"]
mod l6_load;
#[path = "laws/l7_move.rs"]
mod l7_move;
#[path = "laws/later_stages.rs"]
mod later_stages;
#[path = "laws/link_load.rs"]
mod link_load;
#[path = "laws/link_rule.rs"]
mod link_rule;
#[path = "laws/load.rs"]
mod load;
#[path = "laws/load_limit.rs"]
mod load_limit;
#[path = "laws/load_stage.rs"]
mod load_stage;
// #4407: the pins of "no silent recovery", outside `laws/` (another PR
// edits that directory at the same time).
#[path = "no_silent/entry.rs"]
mod no_silent_entry;
#[path = "no_silent/exit.rs"]
mod no_silent_exit;
#[path = "laws/order.rs"]
mod order;
#[path = "laws/order_link.rs"]
mod order_link;
#[path = "laws/plan.rs"]
mod plan;
#[path = "laws/refusals.rs"]
mod refusals;
#[path = "laws/region.rs"]
mod region;
#[path = "laws/registry.rs"]
mod registry;
#[path = "laws/seed_pick.rs"]
mod seed_pick;
#[path = "laws/spiral_guide.rs"]
mod spiral_guide;
#[path = "laws/spiral_recipe.rs"]
mod spiral_recipe;
#[path = "laws/standins.rs"]
mod standins;
#[path = "laws/trochoidal_recipe.rs"]
mod trochoidal_recipe;
#[path = "laws/trochoidal_recipe_refusals.rs"]
mod trochoidal_recipe_refusals;
#[path = "laws/trochoidal_recipe_t_pocket.rs"]
mod trochoidal_recipe_t_pocket;
