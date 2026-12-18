//! Posting permits the same geometric chord band with different cutters.
//! Provenance: the local #7091 faceted plate fixture and binary STL writer.

use super::{
    clean_with_credit, finish_with_face, first_setup, generate, milled_bore, tool, FACE_TOOL,
    SIDE_ON,
};
use super::super::{
    add, chord_band_centre, circle, coarse_plate, drill_op, hole_centre, plate_with,
    world_with_import, World, SIDES,
};
use camcraft_app::commands::{AddTool, CreateSetup, History, ImportModel};
use camcraft_app::drilling::{recognize, CycleChoice};
use camcraft_app::geometry::{Point3, Triangle};
use camcraft_app::operation::OpParams;
use camcraft_app::posting::{post_setup_unwritten, verification_report};
use camcraft_app::setup_stock::StockSource;
use camcraft_app::stock_export::stl_bytes;
use camcraft_app::stock_sim::simulate_document;
use camcraft_app::tools::ToolKind;
use std::io::{BufWriter, Write};

fn cycle_case(kind: ToolKind, cycle: CycleChoice, label: &str) -> (World, History) {
    let centre = hole_centre();
    let (world, mut history) = first_setup(coarse_plate(centre, false));
    let mut cutter = tool(FACE_TOOL);
    cutter.kind = kind;
    cutter.diameter = 5.5;
    cutter.shank_d = 5.5;
    cutter.flute_len = 30.0;
    cutter.tip_angle = 0.0;
    history.execute(&world, AddTool::new(&world, "HoleCutter", cutter).expect("hole cutter"));
    let mut params = drill_op(centre, true, None);
    if let OpParams::Drill { cycle: choice, .. } = &mut params {
        *choice = cycle;
    }
    generate(&world, &mut history, label, "HoleCutter", params);
    (world, history)
}

fn reamer() -> (World, History) {
    cycle_case(ToolKind::Reamer, CycleChoice::Ream, "Reamer")
}

fn boring_bar() -> (World, History) {
    cycle_case(ToolKind::Bore, CycleChoice::Bore, "BoringBar")
}

fn milling_params(centre: (f64, f64), radius: f64) -> OpParams {
    let mut params = milled_bore(centre, radius, 22.0, 0.5);
    if let OpParams::Bore { holes, .. } = &mut params {
        // Feed into the uncut stock from above its top.
        holes[0].entry_z = 22.0;
    }
    params
}

fn circular_mill() -> (World, History) {
    let centre = chord_band_centre(2.7 * 0.125, SIDES);
    let (world, mut history) = first_setup(coarse_plate(centre, false));
    let mut mill = tool(FACE_TOOL);
    mill.diameter = 5.4;
    mill.shank_d = 5.4;
    mill.flute_len = 30.0;
    history.execute(&world, AddTool::new(&world, "BoreMill", mill).expect("bore mill"));
    generate(&world, &mut history, "CircularBore", "BoreMill", milling_params(centre, 2.75));
    (world, history)
}

fn stl_drill() -> (World, History) {
    // At this X, quantizing the nominal Ø5.50 bore's vertices to STL f32
    // shifts the fitted radius by more than the old 0.000001 mm threshold.
    let shift = 512.0;
    let (x, y) = hole_centre();
    let shifted = |p: Point3| Point3::new(p.x + shift, p.y, p.z);
    let facets: Vec<_> = coarse_plate((x, y), false)
        .facets.iter()
        .map(|t| Triangle::new(shifted(t.a), shifted(t.b), shifted(t.c)))
        .collect();
    let mut import = ImportModel::from_bytes("part.stl", &stl_bytes(&facets), None).expect("binary STL");
    import.name = "part".into();
    let holes = recognize(&import.mesh.facets);
    let [hole] = holes.as_slice() else { panic!("expected exactly one fitted bore: {holes:?}") };
    assert!(hole.through);
    let change = (hole.radius - 2.75).abs();
    assert!(change > 1e-6 && change < 0.0001, "STL radius fit was {}", hole.radius);
    println!("binary STL fitted radius {:.9} mm for nominal 2.750 mm drill", hole.radius);

    let (world, mut history) = world_with_import(import, shift);
    history.execute(&world, CreateSetup::new(&world, None, None).expect("Setup1"));
    add(&world, &mut history, "DrillImported", drill_op((hole.xy.x, hole.xy.y), true, None));
    (world, history)
}

fn one_setup(fixture: fn() -> (World, History)) {
    let (world, _) = fixture();
    println!("one setup posted: {}", clean_with_credit(&world));
}

fn side_on(fixture: fn() -> (World, History)) {
    let (world, mut history) = fixture();
    let single = clean_with_credit(&world);
    finish_with_face(&world, &mut history, SIDE_ON, StockSource::FromPrevious);
    let carried = clean_with_credit(&world);
    assert_eq!(single, carried);
    println!("one and two setups posted: {carried}");
}

#[test]
fn one_setup_reamer() { one_setup(reamer); }

#[test]
fn one_setup_boring_bar() { one_setup(boring_bar); }

#[test]
fn one_setup_circular_mill() { one_setup(circular_mill); }

#[test]
fn one_setup_binary_stl_nominal_drill() { one_setup(stl_drill); }

#[test]
fn side_on_reamer() { side_on(reamer); }

#[test]
fn side_on_boring_bar() { side_on(boring_bar); }

#[test]
fn side_on_circular_mill() { side_on(circular_mill); }

#[test]
fn side_on_binary_stl_nominal_drill() { side_on(stl_drill); }

const PROGRAMS: usize = 96;

fn sample(state: &mut u64) -> f64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
    f64::from((*state >> 32) as u32) / f64::from(u32::MAX)
}

fn sampled_program(index: usize, state: &mut u64) -> (World, History) {
    let radius = 2.4 + 0.6 * sample(state);
    let (kind, cycle) = [
        (ToolKind::Drill, CycleChoice::Drill),
        (ToolKind::Reamer, CycleChoice::Ream),
        (ToolKind::Bore, CycleChoice::Bore),
        (ToolKind::EndMill, CycleChoice::Auto),
    ][index % 4];
    let cut_radius = match index / 4 % 3 {
        0 => radius,
        1 => radius + 0.07 + 0.06 * sample(state),
        _ => radius - 0.04 - 0.15 * sample(state),
    };
    let mill = kind == ToolKind::EndMill;
    let tool_radius = if mill { cut_radius - 0.05 } else { cut_radius };
    let size = tool_radius * 0.125;
    let angle = std::f64::consts::PI / SIDES as f64;
    let r = radius - 0.002 - 0.004 * sample(state);
    let centre = (-30.0 + 100.5 * size - r * angle.cos(), -30.0 + 120.5 * size - r * angle.sin());
    let offset = match index / 12 % 2 {
        0 => (0.0, 0.0),
        _ => (0.18 * sample(state) - 0.09, 0.18 * sample(state) - 0.09),
    };
    let dest = (centre.0 + offset.0, centre.1 + offset.1);
    let (world, mut history) = first_setup(plate_with(&circle(centre, radius, SIDES), false));
    let mut cutter = tool(if kind == ToolKind::Drill { "DR-0550" } else { FACE_TOOL });
    cutter.kind = kind;
    cutter.diameter = 2.0 * tool_radius;
    cutter.shank_d = cutter.diameter;
    cutter.flute_len = 30.0;
    history.execute(&world, AddTool::new(&world, "SampleTool", cutter).expect("sampled cutter"));
    let mut params = if mill {
        milling_params(dest, cut_radius)
    } else {
        drill_op(dest, true, None)
    };
    if let OpParams::Drill { cycle: choice, holes, .. } = &mut params {
        *choice = cycle;
        holes[0].radius = cut_radius;
    }
    generate(&world, &mut history, "SampleBore", "SampleTool", params);
    (world, history)
}

/// Run against both revisions with the same seed and compare the files.
/// Each record contains every cell's deviation, the verification report
/// outcome and note, and the post outcome.
#[test]
#[ignore = "writes a comparison file for the origin/main property check"]
fn single_setup_property_sample() {
    let mut seed = 0x6545_7091_d4ab_1e73;
    let output = std::env::var_os("CAMCRAFT_6545_VERDICT_FILE").expect("verdict comparison path");
    let mut output = BufWriter::new(std::fs::File::create(output).expect("create verdict file"));
    let (mut cells, mut credited, mut gouged, mut posted) = (0, 0, 0, 0);
    for index in 0..PROGRAMS {
        let (world, _) = sampled_program(index, &mut seed);
        let dev = simulate_document(&world).expect("sampled program verdict").dev;
        writeln!(output, "{index} {} {} {} {} {}", dev.cells_x, dev.cells_y, dev.cell, dev.tol, dev.gouge_cells)
            .expect("write lattice");
        for value in dev.dev {
            let value = if value.is_nan() { f64::NAN } else { value };
            output.write_all(&value.to_le_bytes()).expect("write cell verdict");
            cells += 1;
        }
        let report = verification_report(&world);
        let did_post = post_setup_unwritten(&world).is_ok();
        writeln!(output, "{did_post} {:?} {:?}", report.problems, report.not_judged).expect("write post verdict");
        credited += usize::from(report.not_judged.is_some_and(|note| note.contains("chords of the round wall")));
        gouged += usize::from(dev.gouge_cells > 0);
        posted += usize::from(did_post);
    }
    output.flush().expect("finish verdict file");
    assert!(credited > 0 && gouged > 0 && posted > 0, "sample covers credit, posting, and refusal");
    println!("{PROGRAMS} programs, {cells} individual cells, {credited} credited programs, {gouged} gouge refusals, {posted} posts");
}
