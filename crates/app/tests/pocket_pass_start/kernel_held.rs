//! #4715: a 2D Pocket on the kernel route whose Offset rings spiral breaks
//! (#3933: an incomplete verdict with a named gap) is shown and held. The
//! generate command keeps the path in the cache, with the warning
//! `PlanIncomplete` that names the break (place, reason, Z level). The
//! post refuses the operation by name. Undo, the project file and MCP
//! `verify` carry the warning. A pocket whose spiral does not break stays
//! complete and posts.

use super::{EM8, Server, Value, json, model, sel};
use crate::area_support::*;
use crate::pocket_support::{block_with_pocket, height_field};
use camcraft_app::geometry::Mesh;
use camcraft_app::commands::GenerateOperation;
use camcraft_app::machining2d::{KERNEL_POCKET_NOT_AS_ASKED, read_held};
use camcraft_app::operation::{HeightReference, OpStatus, status_of};
use camcraft_app::pathkernel::PlannerEngine;
use camcraft_app::pathkernel::load::SPIRAL_BREAK;
use camcraft_app::posting;
use camcraft_app::verify::{IncompleteCause, Warning};

/// The block top and the pocket floor: one level of 2 mm.
const TOP: f64 = 20.0;
const FLOOR: f64 = 18.0;

/// An E-shaped pocket (spine 20 x 60, three arms 30 long and 14 wide), at
/// the place of the kernel law k3 fixture since #4714 (`e_pocket`, x 0..50,
/// y 0..60), sunk from `TOP` to `FLOOR` in an 80 x 90 block. The E is not
/// star-shaped, so `block_with_pocket` cannot build it: an axis-aligned
/// height field does. At the load 0.15 and the stepover 2 one revolution of
/// its spiral cannot stay in its band (EM-0800-4FL): the spiral breaks once,
/// where the middle arm leaves the spine (read on this tree: (16.080,
/// 30.000), as k3). The T of #3933 no longer breaks after #4714. (Read on
/// this tree: the same E moved round the origin does not break at 0.15.)
fn e_block() -> Mesh {
    let xs = [-15.0, 0.0, 20.0, 50.0, 65.0];
    let ys = [-15.0, 0.0, 14.0, 23.0, 37.0, 46.0, 60.0, 75.0];
    // Cells (column, row) of the E: the spine, then the three arms.
    let pocket = |i: usize, j: usize| (i == 1 && (1..=6).contains(&j)) || (i == 2 && matches!(j, 1 | 3 | 5));
    height_field(&xs, &ys, |i, j| if pocket(i, j) { FLOOR } else { TOP })
}

/// A 20 x 20 square pocket: its spiral does not break.
fn square_ring() -> Vec<(f64, f64)> {
    vec![(10.0, -10.0), (10.0, 10.0), (-10.0, 10.0), (-10.0, -10.0)]
}

/// The block `part`, the stock box round it, the tool, and the Offset rings
/// pocket "P" on the pocket floor (load `load`, stepover 2).
fn world_with(part: Mesh, load: f64) -> (World, History) {
    let world = new_world();
    let mut h = History::default();
    h.execute(&world, ImportModel::from_mesh("part", part));
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 80.0, dy: 90.0, dz: TOP }, Default::default()).expect("stock"));
    let tool = catalog().into_iter().find(|(n, _)| *n == EM8).map(|(_, t)| t).expect("catalog tool");
    h.execute(&world, AddTool::new(&world, EM8, tool).expect("tool"));
    let src = sel("part", super::horizontal_face(&world, "part", FLOOR));
    let mut p = pocket(TOP, FLOOR);
    if let OpParams::Pocket { clearance_z, top_z, bottom_z, stepdown, stepover, strategy, entry, helix_radius, optimal_load, .. } = &mut p {
        *clearance_z = Height { reference: HeightReference::TopOfStock, offset: 5.0 };
        *top_z = Height { reference: HeightReference::TopOfStock, offset: 0.0 };
        *bottom_z = Height { reference: HeightReference::BottomOfSelection, offset: 0.0 };
        *stepdown = 2.0;
        *stepover = 2.0;
        *strategy = PocketStrategy::OffsetRings;
        *entry = Entry3D::Helix;
        *helix_radius = 1.5;
        *optimal_load = load;
    }
    h.execute(&world, CreateOperation::new(&world, "P", EM8, src, p).expect("create"));
    (world, h)
}

fn post(world: &World, tag: &str) -> Result<String, String> {
    let dir = std::env::temp_dir().join(format!("camcraft-4715-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let cps = posting::builtin_post_text("Fanuc").expect("built-in post");
    let posted = posting::post_script(world, &dir.join("prog.nc"), cps).map(|p| p.program).map_err(|e| e.to_string());
    let _ = std::fs::remove_dir_all(&dir);
    posted
}

fn call(s: &mut Server, id: i64, name: &str, args: Value) -> Value {
    let msg = json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": args } });
    s.handle(&msg).expect("a response")["result"].clone()
}

#[test]
fn kernel_held_a_spiral_break_is_shown_and_held_at_the_post() {
    let (world, mut h) = world_with(e_block(), 0.15);
    h.execute(&world, GenerateOperation::new_on(&world, "P", PlannerEngine::New).expect("a spiral break keeps its path"));
    let e = model::find_by_name(&world, "P").expect("op");
    let cache = model::toolpath_of(&world, &e).expect("the path is cached");
    eprintln!("notes {:?}\nwarnings {:?}", cache.path.notes, cache.warnings);
    assert!(!cache.path.moves.is_empty(), "the path is shown");
    assert_eq!(status_of(&world, &e), OpStatus::Ok, "the cache is current");
    // The warning names the break: place, reason and Z level.
    let held = cache.path.notes.iter().find_map(|n| read_held(n)).unwrap_or_else(|| panic!("the held note: {:?}", cache.path.notes));
    assert_eq!(held.3, SPIRAL_BREAK, "the reason");
    assert!(held.0 >= 1 && (held.1 - 16.080).abs() < 1e-3 && (held.2 - 30.000).abs() < 1e-3, "the place: {held:?}");
    assert!((held.4 - FLOOR).abs() < 1e-6, "the level: {held:?}");
    let w = cache.warnings.iter().find(|w| matches!(w, Warning::PlanIncomplete { .. })).copied();
    let Some(w @ Warning::PlanIncomplete { gaps, x_mm, y_mm, z_mm, cause, .. }) = w else {
        panic!("no PlanIncomplete: {:?}", cache.warnings);
    };
    assert_eq!(cause, IncompleteCause::SpiralBreak);
    assert!(gaps >= 1 && (x_mm - held.1).abs() < 1e-9 && (y_mm - held.2).abs() < 1e-9 && (z_mm - FLOOR).abs() < 1e-6, "{w:?}");
    let text = w.to_string();
    assert!(text.contains("the offset spiral breaks") && text.contains(&format!("at Z {FLOOR:.3}")) && text.contains(&format!("({x_mm:.3}, {y_mm:.3})")), "{text}");
    assert!(w.blocks_post(), "{text}");
    // The post refuses the operation by name: only a warning that blocks
    // the post becomes a line of the refusal.
    let err = post(&world, "held").expect_err("an incomplete operation never posts");
    eprintln!("post: {err}");
    assert!(err.contains("P: incomplete: the offset spiral breaks"), "refused by name: {err}");
    // The project file and MCP `verify` carry the held state.
    let dir = std::env::temp_dir().join(format!("camcraft-4715-file-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let file = dir.join("held.camproj");
    project::save(&world, &file).expect("save");
    let mut s = Server::new();
    let open = call(&mut s, 1, "open_project", json!({ "path": file.display().to_string() }));
    let report = call(&mut s, 2, "verify", json!({ "name": "P" })).to_string();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(open["isError"] != json!(true), "{open}");
    assert!(report.contains("\\\"kind\\\":\\\"plan_incomplete\\\"") || report.contains("\"kind\":\"plan_incomplete\""), "MCP names the held state: {report}");
    assert!(report.contains("the offset spiral breaks"), "{report}");
    // Undo takes the held cache away with the generation.
    h.undo(&world);
    assert!(model::toolpath_of(&world, &e).is_none(), "undo removes the held cache");
    assert!(cache.path.notes.iter().any(|n| n.starts_with(KERNEL_POCKET_NOT_AS_ASKED)));
}

/// #4879: the complete spiral is not incomplete; it is experimental (a
/// kernel path), and that mark holds its post. Sync 4 (#4881): the
/// verifier also finds one crossing of a1's flat circle with the spiral,
/// and it blocks the post too (`kernel_route::held_by_the_mark_and_the_flat_circles`;
/// #7494).
#[test]
fn kernel_held_a_spiral_without_a_break_stays_complete_and_is_held_as_experimental() {
    let (world, mut h) = world_with(block_with_pocket(40.0, 45.0, &square_ring(), FLOOR, TOP), 0.25);
    h.execute(&world, GenerateOperation::new_on(&world, "P", PlannerEngine::New).expect("the square spiral plans"));
    let e = model::find_by_name(&world, "P").expect("op");
    let cache = model::toolpath_of(&world, &e).expect("cached");
    assert!(!cache.warnings.iter().any(|w| matches!(w, Warning::PlanIncomplete { .. })), "{:?}", cache.warnings);
    assert!(!cache.path.notes.iter().any(|n| n.starts_with(KERNEL_POCKET_NOT_AS_ASKED)), "{:?}", cache.path.notes);
    let crossings = super::kernel_route::held_by_the_mark_and_the_flat_circles(&cache.path, &cache.warnings, 1);
    let err = post(&world, "done").expect_err("a kernel path is not posted");
    assert!(err.contains("P: experimental:") && err.contains("CAMCRAFT_PLANNER"), "{err}");
    for [a, b] in crossings {
        assert!(err.contains(&format!("feed moves {a} and {b} cross in XY at shared depth")), "the post names the crossing {a}, {b}: {err}");
    }
}
