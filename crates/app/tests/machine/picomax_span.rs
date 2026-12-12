//! #5767: the Picomax 55 slide is 500 mm long in X. A face whose every
//! position is inside the file's `-500..500` band, but that spans more than
//! the slide, is refused by name at the document check and blocks the post;
//! a face that fits still posts and the check names the check that remains.
//! #5903: the Z span counts each tool's length, so two tool lengths in one
//! set-up that move the Z slide past its 147 mm are refused too.
//!
//! Gate map: covers app::machine (check_ops), post::machine (span).
//! Provenance: our own reading of slide geometry; the Picomax manual strokes
//! in `assets/machines/fehlmann-picomax55.mch`.

use camcraft_app::{
    commands::{AddTool, CreateOperation, GenerateOperation, History, ImportModel, LoadMachine, SetStock},
    geometry::{IDENTITY_Q, Point3, cube},
    machine::{self, MachineCheck, check_document},
    operation::{Height, OpParams, SrcRef},
    posting,
    schema::Location,
    stock::StockShape,
    tools::catalog,
    world::new_world,
};
use flecs_ecs::prelude::World;

const NAME: &str = "Fehlmann Picomax 55 (iTNC 530)";
const TOOL: &str = "EM-0400-2FL";

/// A face over a plate `width` mm in X, centred on the work origin, on the
/// built-in Picomax.
fn face_on_the_picomax(width: f64) -> World {
    let world = new_world();
    let mut h = History::default();
    h.execute(&world, LoadMachine::builtin(&world, NAME).expect("the built-in Picomax"));
    let loc = Location { pos: Point3::new(0.0, 0.0, 0.0), rot: IDENTITY_Q };
    let stock = StockShape::Box { dx: width + 20.0, dy: 60.0, dz: 20.0 };
    h.execute(&world, SetStock::new(&world, stock, loc).expect("stock"));
    let mut tool = catalog().into_iter().find(|(n, _)| *n == TOOL).map(|(_, t)| t).expect("tool");
    // The Picomax spindle turns 9000 rpm at most; the catalog tool asks 12000.
    tool.rpm = 8000.0;
    h.execute(&world, AddTool::new(&world, TOOL, tool).expect("tool"));
    let half = width * 0.5;
    h.execute(&world, ImportModel::from_mesh("part", cube(Point3::new(-half, -30.0, 0.0), Point3::new(half, 30.0, 18.0))));
    let op = OpParams::Face {
        holes: Default::default(), tilt: None, blend_turns: false, blend_radius: None,
        stepover: 3.0, clearance_z: Height::fixed(25.0), cut_z: Height::fixed(18.0),
        top_z: None, stepdown: None, feed: 1200.0, plunge_feed: 300.0, climb: true,
        picks: Default::default(),
    };
    h.execute(&world, CreateOperation::new(&world, "Face1", TOOL, SrcRef::Stock, op).expect("create face"));
    h.execute(&world, GenerateOperation::new(&world, "Face1").expect("generate face"));
    world
}

fn checked(world: &World) -> MachineCheck {
    let (_, m) = machine::of(world);
    check_document(world, &m.expect("the Picomax is mounted")).expect("checks")
}

#[test]
fn the_picomax_states_the_length_of_each_slide() {
    let world = new_world();
    History::default().execute(&world, LoadMachine::builtin(&world, NAME).expect("the built-in Picomax"));
    let (_, m) = machine::of(&world);
    let m = m.expect("mounted");
    let stroke = |n: &str| m.axes.iter().find(|a| a.name == n).and_then(|a| a.stroke);
    assert_eq!((stroke("X"), stroke("Y"), stroke("Z")), (Some(500.0), Some(255.0), Some(147.0)));
}

#[test]
fn a_face_with_legal_positions_that_spans_more_than_the_x_slide_is_refused_and_never_posts() {
    // 600 mm: the path reaches about X -310..310, inside -500..500, but the slide is 500 mm.
    let world = face_on_the_picomax(600.0);
    let c = checked(&world);
    assert!(
        c.problems.iter().any(|p| p.contains("setup") || p.contains("the program"))
            && c.problems.iter().any(|p| p.contains("the program spans") && p.contains(" in X") && p.contains("the slide is 500.000 mm long")),
        "{:?}",
        c.problems
    );
    assert!(!c.problems.iter().any(|p| p.contains("the stroke is")), "no position is outside the band: {:?}", c.problems);
    let report = posting::verification_report(&world);
    assert!(report.problems.iter().any(|p| p.contains("the slide is")), "the span blocks the post: {:?}", report.problems);
    let path = std::env::temp_dir().join(format!("camcraft_picomax_span_{}.nc", std::process::id()));
    let posted = posting::post_setup(&world, &path);
    let _ = std::fs::remove_file(&path);
    assert!(posted.is_err(), "a span past the slide never posts");
}

#[test]
fn a_face_that_fits_the_slide_passes_and_names_the_check_that_remains() {
    let world = face_on_the_picomax(400.0);
    let c = checked(&world);
    assert!(c.problems.is_empty(), "{:?}", c.problems);
    assert!(c.notes.iter().any(|n| n.contains(" X spans ") && n.contains("500.000 mm slide") && n.contains("preset")), "{:?}", c.notes);
}

#[test]
fn two_tool_lengths_in_one_setup_past_the_z_slide_are_refused_and_never_post() {
    // #5903: a second face in the same set-up with the same cutter in a
    // holder 150 mm longer. The tip spans about 7 mm in Z, but the Z slide
    // carries the spindle: its gauge line moves by 150 mm more, past 147 mm.
    let world = face_on_the_picomax(400.0);
    let mut h = History::default();
    let mut long = catalog().into_iter().find(|(n, _)| *n == TOOL).map(|(_, t)| t).expect("tool");
    long.rpm = 8000.0;
    long.holder_len += 150.0;
    h.execute(&world, AddTool::new(&world, "EM-0400-LONG", long).expect("long tool"));
    let op = OpParams::Face {
        holes: Default::default(), tilt: None, blend_turns: false, blend_radius: None,
        stepover: 3.0, clearance_z: Height::fixed(25.0), cut_z: Height::fixed(18.0),
        top_z: None, stepdown: None, feed: 1200.0, plunge_feed: 300.0, climb: true,
        picks: Default::default(),
    };
    h.execute(&world, CreateOperation::new(&world, "Face2", "EM-0400-LONG", SrcRef::Stock, op).expect("create face"));
    h.execute(&world, GenerateOperation::new(&world, "Face2").expect("generate face"));
    let c = checked(&world);
    assert!(
        c.problems.iter().any(|p| p.contains("the program spans") && p.contains(" in Z") && p.contains("the slide is 147.000 mm long")),
        "{:?} {:?}",
        c.problems,
        c.notes
    );
    let report = posting::verification_report(&world);
    assert!(report.problems.iter().any(|p| p.contains("in Z") && p.contains("the slide is")), "the Z span blocks the post: {:?}", report.problems);
    let path = std::env::temp_dir().join(format!("camcraft_picomax_zspan_{}.nc", std::process::id()));
    let posted = posting::post_setup(&world, &path);
    let _ = std::fs::remove_file(&path);
    assert!(posted.is_err(), "a Z span past the slide never posts");
}

#[test]
fn a_stroke_on_a_rotary_axis_refuses_the_file_by_axis_name() {
    // A rotary states travel in degrees; a slide length has no meaning for it.
    const GRBL: &str = include_str!("../../../../assets/machines/grblhal-4axis.mch");
    let mut file: serde_json::Value = serde_json::from_str(GRBL).expect("the shipped file parses");
    fn give_stroke(v: &mut serde_json::Value, name: &str) -> bool {
        if v["name"] == name {
            v["stroke"] = serde_json::json!(360.0);
            return true;
        }
        v.get_mut("parts").and_then(|p| p.as_array_mut()).is_some_and(|ps| ps.iter_mut().any(|p| give_stroke(p, name)))
    }
    assert!(give_stroke(&mut file["kinematics"]["default"], "A"), "the A axis part is in the file");
    let e = machine::parse_mch(&file.to_string()).expect_err("a rotary stroke is refused");
    assert!(e.contains("axis A") && e.contains("rotary"), "{e}");
}
