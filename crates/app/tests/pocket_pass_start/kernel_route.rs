//! #3752: the 2D Pocket through the real generate path with the planner
//! engine given (`GenerateOperation::new_on`, `operation::generate_on`;
//! #4055: a test passes the engine, it never sets the process setting).
//! Under "new" the path kernel plans the pocket: it generates, and the
//! verifier finds nothing that blocks the post. #4879: the path is
//! experimental, and each post route (app, mounts, per operation, MCP and
//! the script verb) refuses it by name. Under the default engine the op is the old planner's,
//! unchanged. The options that the first recipe does not plan are refused
//! by name, and each other phase-1 kind is still refused under "new".

use super::{EM8, PassStart, Server, Value, json, PocketStrategy, R8, fig8_world, horizontal_face, model, sel};
use crate::motion_common::law_measure::{EntryKind as MeasuredEntry, Readings, Spec, measure};
use camcraft_app::geo2d::{Loop, Point2, Region};
use crate::area_support::*;
use crate::pocket_support::{block_with_pocket, rounded_rect};
use camcraft_app::commands::{CreateOperation, GenerateOperation, ImportModel};
use camcraft_app::machining2d::{KERNEL_POCKET_NOTE, RestParams, RestSource};
use camcraft_app::machining3d::Entry3D;
use camcraft_app::operation::{self, HeightReference, KERNEL_KINDS, OpType, PHASE1_KINDS, check_engine, generate_on};
use camcraft_app::pathkernel::PlannerEngine;
use camcraft_app::pathkernel::entry::NO_SAFE_ENTRY;
use camcraft_app::posting;
use camcraft_app::verify::Warning;

/// A 60 x 40 x 20 block with a 20 x 20 pocket 10 mm deep, EM-0800-4FL.
fn block_world() -> (World, History) {
    let world = new_world();
    let mut h = History::default();
    h.execute(&world, ImportModel::from_mesh("part", block_with_pocket(30.0, 20.0, &rounded_rect(10.0, 10.0, 0.0, 1), 10.0, 20.0)));
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 60.0, dy: 40.0, dz: 20.0 }, Default::default()).expect("stock"));
    let tool = catalog().into_iter().find(|(n, _)| *n == EM8).map(|(_, t)| t).expect("catalog tool");
    h.execute(&world, AddTool::new(&world, EM8, tool).expect("tool"));
    (world, h)
}

/// A Waterline pocket on the floor of the block pocket: two levels of 5 mm,
/// the entry `entry`.
fn block_op(world: &World, h: &mut History, name: &str, entry: Entry3D, strategy: PocketStrategy) {
    let src = sel("part", horizontal_face(world, "part", 10.0));
    let mut p = pocket(20.0, 10.0);
    if let OpParams::Pocket { clearance_z, top_z, bottom_z, stepdown, stepover, strategy: s, entry: en, helix_radius, .. } = &mut p {
        *clearance_z = Height { reference: HeightReference::TopOfStock, offset: 5.0 };
        *top_z = Height { reference: HeightReference::TopOfStock, offset: 0.0 };
        *bottom_z = Height { reference: HeightReference::BottomOfSelection, offset: 0.0 };
        *stepdown = 5.0;
        *stepover = 3.0;
        *s = strategy;
        *en = entry;
        *helix_radius = 2.0;
    }
    h.execute(world, CreateOperation::new(world, name, EM8, src, p).expect("create"));
}

fn op_of(world: &World, name: &str) -> Operation {
    let e = model::find_by_name(world, name).expect("op");
    model::operation_of(world, &e).expect("operation")
}

/// The one warning that holds the post of a kernel path that the verifier
/// passes (#4879): `KernelExperimental`, and nothing else.
fn only_the_experimental_hold(warns: &[Warning]) {
    let blocking: Vec<_> = warns.iter().filter(|w| w.blocks_post()).collect();
    assert!(
        blocking.len() == 1 && matches!(blocking[0], Warning::KernelExperimental { .. }),
        "the verifier passes the kernel pocket, and only the experimental mark holds it: {blocking:?}"
    );
}

/// Sync 4 of `side/path-kernel` (#4881): main's exact helix (a1, #7437)
/// cuts a flat circle of the helix radius on the floor after each helix,
/// and a later cut runs through it. The verifier finds `n` feed crossings,
/// each with one move of a flat circle, and each blocks the post next to
/// the experimental mark; nothing else blocks it. #7494 (the a2 seed pick
/// of the 2D Pocket kind) reads them again. The crossings, for the post.
pub(super) fn held_by_the_mark_and_the_flat_circles(path: &Toolpath, warns: &[Warning], n: usize) -> Vec<[usize; 2]> {
    let flat: Vec<usize> = crate::motion_common::law_measure::flat_circle::flat_circles(path).into_iter().flatten().collect();
    let crossings: Vec<[usize; 2]> = warns.iter().filter_map(|w| if let Warning::Crossing { moves } = w { Some(*moves) } else { None }).collect();
    assert_eq!(crossings.len(), n, "the verifier's crossings of the kernel pocket (a1 flat circle): {warns:?}");
    assert!(crossings.iter().all(|p| p.iter().any(|i| flat.contains(i))), "each crossing is a move of a1's flat circle {flat:?}: {crossings:?}");
    let blocking: Vec<_> = warns.iter().filter(|w| w.blocks_post()).collect();
    let marks = blocking.iter().filter(|w| matches!(w, Warning::KernelExperimental { .. })).count();
    assert!(
        marks == 1 && blocking.len() == n + 1 && blocking.iter().all(|w| matches!(w, Warning::KernelExperimental { .. } | Warning::Crossing { .. })),
        "the experimental mark and the flat circle crossings hold the kernel pocket, nothing else: {blocking:?}"
    );
    crossings
}

/// A refusal of the hold names the operation and the setting.
fn names_the_hold(err: &str, route: &str) {
    assert!(err.contains("K1: experimental: the path kernel planned this path"), "{route}: the op by name: {err}");
    assert!(err.contains("CAMCRAFT_PLANNER"), "{route}: the setting by name: {err}");
}

/// K1 generated on the path kernel, through the generate command.
fn kernel_world() -> (World, History) {
    let (world, mut h) = block_world();
    block_op(&world, &mut h, "K1", Entry3D::Helix, PocketStrategy::Waterline);
    h.execute(&world, GenerateOperation::new_on(&world, "K1", PlannerEngine::New).expect("generate on the kernel"));
    (world, h)
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("camcraft-4879-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

/// #3752, reversed by #4879 (decision 4882 D3): the kernel plans the
/// pocket, but the path is experimental and the app post refuses it by
/// name. Sync 4 (#4881): the verifier also finds one crossing of a1's flat
/// circle on each of the two levels, and it blocks the post too
/// (`held_by_the_mark_and_the_flat_circles`; #7494).
#[test]
fn kernel_route_pocket_generates_verifies_and_is_held_at_the_post() {
    let (world, mut h) = block_world();
    block_op(&world, &mut h, "K1", Entry3D::Helix, PocketStrategy::Waterline);
    let (path, warns) = generate_on(&world, &op_of(&world, "K1"), "K1", PlannerEngine::New).expect("the kernel plans the pocket");
    eprintln!("kernel: {} moves, notes {:?}, warnings {warns:?}", path.moves.len(), path.notes);
    assert!(path.notes.iter().any(|n| n == KERNEL_POCKET_NOTE), "the status line names the kernel");
    let crossings = held_by_the_mark_and_the_flat_circles(&path, &warns, 2);
    h.execute(&world, GenerateOperation::new_on(&world, "K1", PlannerEngine::New).expect("generate on the kernel"));
    assert_eq!(operation::experimental_ops(&world), vec!["K1".to_owned()], "the status line marks K1");
    let dir = temp_dir("app");
    let cps = posting::builtin_post_text("Fanuc").expect("built-in post");
    let posted = posting::post_script(&world, &dir.join("prog.nc"), cps).map(|p| p.program);
    let wrote = dir.join("prog.nc").exists();
    let _ = std::fs::remove_dir_all(&dir);
    let err = posted.expect_err("a kernel path is never posted");
    names_the_hold(&err, "app");
    for [a, b] in crossings {
        assert!(err.contains(&format!("feed moves {a} and {b} cross in XY at shared depth")), "the post names the crossing {a}, {b}: {err}");
    }
    assert!(!wrote, "nothing is written");
}

/// #4879: the mount and per-operation routes (the script `post` verb and
/// the CLI use them) hold the kernel path too.
#[test]
fn kernel_route_mount_and_per_op_routes_hold_the_post() {
    let (world, _h) = kernel_world();
    let dir = temp_dir("routes");
    let mounts = posting::post_mounts(&world, &dir.join("prog.nc")).map(|_| ());
    let per_op = posting::post_per_op(&world, &dir, "prog").map(|_| ());
    let files = std::fs::read_dir(&dir).map(|d| d.count()).unwrap_or(0);
    let _ = std::fs::remove_dir_all(&dir);
    names_the_hold(&mounts.expect_err("post_mounts holds the kernel path"), "mounts");
    names_the_hold(&per_op.expect_err("post_per_op holds the kernel path"), "per op");
    assert_eq!(files, 0, "nothing is written");
}

/// #4879: the MCP `post` tool (the script `post` verb, `api::v_post`)
/// refuses the kernel path by name, and MCP `verify` names the mark.
#[test]
fn kernel_route_mcp_post_and_verify_hold_the_kernel_path() {
    let (world, _h) = kernel_world();
    let dir = temp_dir("mcp");
    let file = dir.join("kernel.camproj");
    project::save(&world, &file).expect("save");
    let mut s = Server::new();
    let call = |s: &mut Server, id: i64, name: &str, args: Value| {
        let msg = json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": args } });
        s.handle(&msg).expect("a response")["result"].clone()
    };
    let open = call(&mut s, 1, "open_project", json!({ "path": file.display().to_string() }));
    let out = dir.join("prog.nc");
    let posted = call(&mut s, 2, "post", json!({ "output": out.display().to_string(), "post": "Fanuc" }));
    let report = call(&mut s, 3, "verify", json!({ "name": "K1" })).to_string();
    let wrote = out.exists();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(open["isError"] != json!(true), "{open}");
    assert_eq!(posted["isError"], json!(true), "MCP post refuses: {posted}");
    names_the_hold(&posted.to_string(), "mcp post");
    assert!(!wrote, "nothing is written");
    assert!(report.contains("kernel_experimental"), "MCP verify names the mark: {report}");
}

#[test]
fn kernel_route_default_engine_keeps_the_old_pocket() {
    let (world, mut h) = block_world();
    block_op(&world, &mut h, "K1", Entry3D::Helix, PocketStrategy::Waterline);
    let op = op_of(&world, "K1");
    let (old, _) = generate_on(&world, &op, "K1", PlannerEngine::Old).expect("the old planner");
    let (default, _) = generate_on(&world, &op, "K1", PlannerEngine::default()).expect("the default");
    h.execute(&world, GenerateOperation::new(&world, "K1").expect("generate"));
    let cached = model::toolpath_of(&world, &model::find_by_name(&world, "K1").expect("op")).expect("cached").path.clone();
    assert!(!old.notes.iter().any(|n| n == KERNEL_POCKET_NOTE), "the default is the old planner");
    assert_eq!(old.moves, default.moves, "the default engine is the old planner");
    assert_eq!(old.moves, cached.moves, "the command reads the default engine");
    assert!(operation::experimental_ops(&world).is_empty(), "#4879: the old planner's path is not experimental");
}

#[test]
fn kernel_route_refuses_what_the_recipe_does_not_plan() {
    let (world, mut h) = block_world();
    block_op(&world, &mut h, "Plunge", Entry3D::Plunge, PocketStrategy::Waterline);
    let e = generate_on(&world, &op_of(&world, "Plunge"), "Plunge", PlannerEngine::New).expect_err("refused by name");
    assert!(e.to_string().contains(NO_SAFE_ENTRY), "a closed pocket with no hole and no helix or ramp: {e}");
    // A document written past the door of the command (Adaptive is refused at creation).
    let mut op = op_of(&world, "Plunge");
    if let OpParams::Pocket { strategy, entry, .. } = &mut op.params {
        *strategy = PocketStrategy::Adaptive;
        *entry = Entry3D::Helix;
    }
    let e = generate_on(&world, &op, "Plunge", PlannerEngine::New).expect_err("refused by name");
    assert!(e.to_string().contains("Adaptive"), "{e}");
    // A world of its own: no operation is ahead of the rest pocket.
    let (world, mut h) = block_world();
    block_op(&world, &mut h, "Rest", Entry3D::Helix, PocketStrategy::Waterline);
    let mut op = op_of(&world, "Rest");
    if let OpParams::Pocket { rest, .. } = &mut op.params {
        *rest = Some(RestParams {
            source: RestSource::EnteredTool,
            previous_tool_diameter: 12.0,
            previous_corner_radius: 0.0,
            previous_stock_to_leave: 0.0,
            allowance: 0.0,
        });
    }
    // #3753: the kernel plans the entered previous tool; the rest stock of
    // the previous operations is still refused by name.
    if let OpParams::Pocket { rest: Some(r), .. } = &mut op.params {
        r.source = RestSource::PreviousOperations;
    }
    let e = generate_on(&world, &op, "Rest", PlannerEngine::New).expect_err("refused by name");
    assert!(e.to_string().contains("rest machining") && e.to_string().contains("previous operations") && e.to_string().contains("#3753"), "{e}");
    for kind in PHASE1_KINDS.into_iter().filter(|k| !KERNEL_KINDS.contains(k)) {
        let e = check_engine(kind, PlannerEngine::New).expect_err("still refused under new");
        assert!(e.to_string().contains("does not plan"), "{kind}: {e}");
    }
    assert_eq!(check_engine(OpType::Pocket, PlannerEngine::New), Ok(()), "the 2D Pocket passes under new");
}

/// #1449 / #5702: a typed pre-drilled hole that ends above the deepest cut
/// is refused with the numbers on both planner routes. The kernel route
/// once skipped the depth check and returned a path.
#[test]
fn kernel_route_refuses_a_typed_hole_above_the_deepest_cut() {
    let (world, mut h) = block_world();
    block_op(&world, &mut h, "T1", Entry3D::Helix, PocketStrategy::Waterline);
    let mut op = op_of(&world, "T1");
    if let Some(l) = op.params.links_mut() {
        l.approach.predrilled = true;
        // Open to Z 17 only; the pocket floor is at Z 10.
        l.approach.typed_hole = Some(camcraft_app::links::TypedHole { x: 0.0, y: 0.0, diameter: 10.0, bottom_z: 17.0, exists: true });
    }
    for engine in [PlannerEngine::Old, PlannerEngine::New] {
        let e = generate_on(&world, &op, "T1", engine).expect_err("a typed hole above the deepest cut is refused");
        assert!(e.to_string().contains("is open only to Z 17.000 - above the deepest cut at Z 10.000"), "{engine:?}: {e}");
    }
}

/// #5781 / #5702: the typed point is a world point on the kernel route
/// too. Under a WCS yaw the first descent below the top of the block is
/// down the hole at the typed world place, on both planner routes, never
/// at its place in the turned planning frame. Only the order of the yaw
/// conversion ahead of the kernel branch in `generate` once held this.
#[test]
fn kernel_route_keeps_a_typed_hole_at_its_world_place_under_a_wcs_yaw() {
    const TOP: f64 = 20.0;
    for (ox, oy, deg) in [(0.0, 0.0, 90.0), (5.0, -3.0, 90.0), (2.0, 1.0, -30.0)] {
        let (world, mut h) = block_world();
        let rot = camcraft_app::geometry::quat_from_euler(0.0, 0.0, f64::to_radians(deg));
        let at = Location { pos: Point3::new(ox, oy, TOP), rot };
        h.execute(&world, camcraft_app::commands::SetWcsOrigin::new(&world, at).expect("yaw the WCS"));
        block_op(&world, &mut h, "T1", Entry3D::Helix, PocketStrategy::Waterline);
        let mut op = op_of(&world, "T1");
        if let Some(l) = op.params.links_mut() {
            l.approach.predrilled = true;
            // Open to the pocket floor (Z 10), off the centre: under a turn
            // of 90 degrees its place in the planning frame is X0 Y3.
            l.approach.typed_hole = Some(camcraft_app::links::TypedHole { x: 3.0, y: 0.0, diameter: 10.0, bottom_z: 10.0, exists: true });
        }
        for engine in [PlannerEngine::Old, PlannerEngine::New] {
            let (path, _) = generate_on(&world, &op, "T1", engine).unwrap_or_else(|e| panic!("{engine:?} origin ({ox}, {oy}) yaw {deg}: plans: {e}"));
            let first = path.moves.iter().find(|m| m.kind != camcraft_app::cl::MoveKind::Rapid && m.to.z < TOP - 1e-6);
            let at = |p: Point3, (x, y): (f64, f64)| (p.x - x).abs() < 1e-6 && (p.y - y).abs() < 1e-6;
            let case = format!("{engine:?} origin ({ox}, {oy}) yaw {deg}");
            assert!(first.is_some(), "{case}: the path cuts");
            // The bug: X3 Y0 taken as a point of the turned frame lands at
            // origin + R(yaw) (3, 0) in the world.
            let (s, c) = f64::to_radians(deg).sin_cos();
            let turned = (ox + 3.0 * c, oy + 3.0 * s);
            assert!(!first.is_some_and(|m| at(m.to, turned)), "{case}: never down at the turned place {turned:?}");
            // The kernel may refuse the hole by name (its leads check) and
            // take the asked helix; else it goes down the hole.
            let refused = path.notes.iter().any(|n| n.contains("a try of the pre-drilled hole was refused by its check"));
            assert!(
                first.is_some_and(|m| at(m.to, (3.0, 0.0))) || (engine == PlannerEngine::New && refused),
                "{case}: the first descent is down the hole at world X3 Y0: {:?}, notes {:?}",
                first.map(|m| m.to),
                path.notes
            );
        }
    }
}

/// #3753 (slice 2): under "new" the path kernel plans rest machining of the
/// 2D Pocket from the entered previous tool. The path cuts only the rest
/// area, the status line names the kernel and the trusted previous tool,
/// and the verifier finds nothing that blocks the post but the
/// experimental mark. The old planner's rest pocket does not change.
#[test]
fn kernel_route_plans_rest_machining_of_the_entered_tool() {
    let (world, mut h) = block_world();
    block_op(&world, &mut h, "Plain", Entry3D::Helix, PocketStrategy::Waterline);
    block_op(&world, &mut h, "Rest", Entry3D::Plunge, PocketStrategy::Waterline);
    let mut op = op_of(&world, "Rest");
    if let OpParams::Pocket { rest, .. } = &mut op.params {
        *rest = Some(RestParams {
            source: RestSource::EnteredTool,
            previous_tool_diameter: 16.0,
            previous_corner_radius: 0.0,
            previous_stock_to_leave: 0.0,
            allowance: 0.0,
        });
    }
    let (old, _) = generate_on(&world, &op, "Rest", PlannerEngine::Old).expect("the old planner plans the rest pocket");
    let (path, warns) = generate_on(&world, &op, "Rest", PlannerEngine::New).expect("the kernel plans the rest pocket");
    eprintln!("kernel rest: {} moves, notes {:?}, warnings {warns:?}", path.moves.len(), path.notes);
    assert!(path.notes.iter().any(|n| n == KERNEL_POCKET_NOTE), "the status line names the kernel: {:?}", path.notes);
    assert!(path.notes.iter().any(|n| n.contains("rest machining trusts the entered previous tool (16 mm")), "the status line names the trusted tool: {:?}", path.notes);
    assert!(!old.notes.iter().any(|n| n == KERNEL_POCKET_NOTE), "the default is the old planner");
    only_the_experimental_hold(&warns);
    // The rest pass cuts less than the plain pocket on the kernel.
    let feed_len = |t: &Toolpath| -> f64 {
        t.moves.windows(2).filter(|w| w[1].kind != camcraft_app::cl::MoveKind::Rapid).map(|w| (w[1].to.x - w[0].to.x).hypot(w[1].to.y - w[0].to.y)).sum()
    };
    let (plain, _) = generate_on(&world, &op_of(&world, "Plain"), "Plain", PlannerEngine::New).expect("the kernel plans the plain pocket");
    eprintln!("feed length: rest {:.1} plain {:.1} old rest {:.1}", feed_len(&path), feed_len(&plain), feed_len(&old));
    assert!(feed_len(&path) > 0.0 && feed_len(&path) < feed_len(&plain), "the rest pass cuts only the rest area");
}

/// The law readings (#4154) of the fig8 pocket, Waterline with a helix,
/// on the old planner and on the kernel: (old, new). `None` for the kernel
/// when it refuses the case by name (the refusal is printed and checked).
fn fig8_readings(start: PassStart) -> (Readings, Option<Readings>) {
    let (world, mut h, name, stock) = fig8_world();
    let zmin = stock.0.z;
    let src = sel(&name, horizontal_face(&world, &name, zmin));
    let mut p = pocket(zmin + 20.0, zmin);
    if let OpParams::Pocket { clearance_z, top_z, bottom_z, stepdown, stepover, strategy, pass_start, entry, helix_radius, .. } = &mut p {
        *clearance_z = Height { reference: HeightReference::TopOfStock, offset: 10.0 };
        *top_z = Height { reference: HeightReference::TopOfStock, offset: 0.0 };
        *bottom_z = Height { reference: HeightReference::BottomOfSelection, offset: 1.5 };
        *stepdown = 10.0;
        *stepover = 3.0;
        *strategy = PocketStrategy::Waterline;
        *pass_start = start;
        *entry = Entry3D::Helix;
        *helix_radius = 2.0;
    }
    let area = AreaControls { containment: Some(Containment::Outside), ..Default::default() };
    h.execute(&world, CreateOperation::new(&world, "P1", EM8, src, p.clone()).expect("create"));
    h.execute(&world, EditOperationParams::with_area(&world, "P1", p, area).expect("area"));
    let op = op_of(&world, "P1");
    let (old, old_warns) = generate_on(&world, &op, "P1", PlannerEngine::Old).expect("the old planner plans fig8");
    let (lo, hi) = stock;
    let pts = vec![Point2::new(lo.x, lo.y), Point2::new(hi.x, lo.y), Point2::new(hi.x, hi.y), Point2::new(lo.x, hi.y)];
    let st = Region::new(vec![Loop::new(pts).expect("loop")]).expect("stock");
    let mut spec = Spec::new(R8, st, hi.z, (1.0 - 3.0 / R8).acos().to_degrees());
    spec.asked_entry = Some(MeasuredEntry::Helix);
    let read = |t: &Toolpath| measure(t, &spec).expect("measured");
    let ro = read(&old);
    eprintln!("fig8 {start:?} old: {} | breaks {}", ro.row(), ro.breaks(false));
    let (new, warns) = match generate_on(&world, &op, "P1", PlannerEngine::New) {
        Ok(v) => v,
        Err(e) => {
            // A refusal by name of a kernel stage: no output reaches the post.
            eprintln!("fig8 {start:?} new: refused: {e}");
            assert!(e.to_string().contains("2D Pocket on the path kernel: "), "fig8 {start:?}: {e}");
            return (ro, None);
        }
    };
    let kinds = |ws: &[Warning]| {
        let mut k: Vec<String> = ws.iter().map(|w| format!("{w:?}").split([' ', '{']).next().unwrap_or("").to_owned()).collect();
        k.sort();
        k.dedup();
        k
    };
    eprintln!("fig8 {start:?} kernel: {} moves, verifier kinds {:?}; old: {} moves, kinds {:?}", new.moves.len(), kinds(&warns), old.moves.len(), kinds(&old_warns));
    // The fixture's tool is short for the 20.5 mm pocket: the old planner
    // has FluteShort and ShankHit too. The kernel adds no unsafe kind.
    let crossings = warns.iter().filter(|w| matches!(w, Warning::Crossing { .. })).count();
    eprintln!("fig8 {start:?} kernel: {crossings} crossing(s)");
    let unsafe_kind = |w: &&Warning| matches!(w, Warning::Gouge { .. } | Warning::RapidInStock { .. } | Warning::RapidInPart { .. } | Warning::PlungeIntoStock { .. });
    let bad: Vec<&Warning> = warns.iter().filter(unsafe_kind).collect();
    assert!(bad.is_empty(), "fig8 {start:?}: the verifier finds {bad:?}");
    // #4300: an entry after a lift once flew its arc lead in from the air
    // across the outer rings cut before it, a Crossing that blocks the
    // post. The entry now plans in its level: no lead crosses a move of it.
    assert_eq!(crossings, 0, "fig8 {start:?}: no feed of the kernel crosses another");
    let old_blocking = kinds(&old_warns.iter().filter(|w| w.blocks_post()).cloned().collect::<Vec<_>>());
    // #4879: the experimental mark holds each kernel path; it is the
    // expected hold, not a finding of the verifier.
    assert!(warns.iter().any(|w| matches!(w, Warning::KernelExperimental { .. })), "fig8 {start:?}: the kernel path is experimental");
    let found = warns.iter().filter(|w| w.blocks_post() && !matches!(w, Warning::KernelExperimental { .. }));
    for k in kinds(&found.cloned().collect::<Vec<_>>()) {
        assert!(old_blocking.contains(&k), "fig8 {start:?}: the kernel adds the blocking kind {k}");
    }
    let rn = read(&new);
    eprintln!("fig8 {start:?} new: {} | breaks {}", rn.row(), rn.breaks(false));
    (ro, Some(rn))
}

/// #3752 pin on fig8: the kernel plans each start (#4324: the Inside start
/// was refused by the order stage); each lift has a named reason, and the
/// kernel lifts no more than the old planner (#4619: also on Inside).
#[test]
#[ignore = "heavy lane: app heavy: pocket_pass_start (#3752: six fig8 generations run past the 60 s debug budget)"]
fn fig8_kernel_pocket_lifts_are_named() {
    for start in PassStart::ALL {
        let (old, new) = fig8_readings(start);
        let new = new.unwrap_or_else(|| panic!("fig8 {start:?} is planned by the kernel"));
        assert_eq!(new.named_lifts, new.lifts.count, "fig8 {start:?}: each lift has a named reason");
        assert!(new.lifts.count <= old.lifts.count, "fig8 {start:?}: the kernel lifts no more than the old planner");
        assert!(new.substituted() == 0 || !new.fallbacks.is_empty(), "fig8 {start:?}: each substituted entry has a fallback (L4)");
    }
}

/// #4619: the Inside start of fig8 lifted 42 times on the kernel and 24
/// times on the old planner. A ring with a full-width stretch now also
/// starts at a vertex near the tool when only that start stays down
/// (24 lifts). Its helix entries, posted as chords, read as helices: no
/// entry is a silent substitute (L4).
#[test]
#[ignore = "heavy lane: app heavy: pocket_pass_start (#4619: two fig8 generations run past the 60 s debug budget)"]
fn fig8_kernel_inside_lifts_no_more_than_old() {
    let (old, new) = fig8_readings(PassStart::Inside);
    let new = new.expect("fig8 Inside is planned by the kernel");
    assert!(new.lifts.count <= old.lifts.count, "fig8 Inside: the kernel lifts no more than the old planner ({} > {})", new.lifts.count, old.lifts.count);
    assert_eq!(new.substituted(), 0, "fig8 Inside: each entry into solid is the asked helix");
    assert!(!new.breaks(false).contains("L4"), "fig8 Inside: L4 holds ({})", new.breaks(false));
}

/// Light twin of `fig8_kernel_pocket_lifts_are_named`: the Auto start only.
#[test]
#[ignore = "light lane: the Auto start of the full test only (#3752); the full test is fig8_kernel_pocket_lifts_are_named"]
fn fig8_kernel_pocket_lifts_are_named_light() {
    let (old, new) = fig8_readings(PassStart::Auto);
    let new = new.expect("fig8 Auto is planned by the kernel");
    assert_eq!(new.named_lifts, new.lifts.count, "fig8 Auto: each lift has a named reason");
    assert!(new.lifts.count <= old.lifts.count, "fig8 Auto: the kernel lifts no more than the old planner");
}
