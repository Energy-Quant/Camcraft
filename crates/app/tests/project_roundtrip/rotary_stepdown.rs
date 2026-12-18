//! #7470: Rotary Flow's radial stepdown and its cap in the file. The
//! keys are additive: an op without a stepdown writes neither key (every
//! older file opens and saves byte for byte as before), stated values
//! ride the file and read back, and a stepdown that is not above 0 or a
//! cap below 1 in a file is refused at the loader.
//! Provenance: our own fixtures.

use camcraft_app::commands::{AddTool, CreateOperation, History, ImportModel};
use camcraft_app::geometry::{cube, Mesh, Point3};
use camcraft_app::model;
use camcraft_app::operation::{seed_params, OpParams, OpType, SrcRef};
use camcraft_app::project::{self, ProjectError};
use camcraft_app::tools::catalog;
use camcraft_app::world::new_world;
use flecs_ecs::prelude::World;

fn doc(stepdown: Option<f64>, max: Option<u32>) -> World {
    let world = new_world();
    let mut h = History::default();
    let tool = catalog().into_iter().find(|(n, _)| *n == "BN-0600").map(|(_, t)| t).expect("ball");
    h.execute(&world, AddTool::new(&world, "BN-0600", tool).expect("tool"));
    let part = cube(Point3::new(-20.0, -5.0, -5.0), Point3::new(20.0, 5.0, 5.0));
    h.execute(&world, ImportModel::from_mesh("part", Mesh::from_facets(part.facets.to_vec())));
    let mut p = seed_params(OpType::RotaryFlow.ordinal());
    let OpParams::RotaryFlow { stepdown: s, max_passes: m, .. } = &mut p else { unreachable!("Rotary Flow") };
    (*s, *m) = (stepdown, max);
    h.execute(&world, CreateOperation::new(&world, "RF", "BN-0600", SrcRef::Entity("part".into()), p).expect("create"));
    world
}

fn ladder_of(world: &World) -> (Option<f64>, Option<u32>) {
    let e = model::find_by_name(world, "RF").expect("op");
    match model::operation_of(world, &e).expect("operation").params {
        OpParams::RotaryFlow { stepdown, max_passes, .. } => (stepdown, max_passes),
        other => panic!("Rotary Flow, got {other:?}"),
    }
}

#[test]
fn no_stepdown_writes_no_key_and_a_stated_one_reads_back() {
    let bare = project::save_text(&doc(None, None)).expect("save");
    assert!(!bare.contains("\"stepdown\"") && !bare.contains("\"max_passes\""), "unset writes no key: {bare}");
    let w = new_world();
    project::open(&w, &bare).expect("open");
    assert_eq!(project::save_text(&w).expect("resave"), bare, "byte for byte");
    let set = project::save_text(&doc(Some(1.25), Some(6))).expect("save");
    assert!(set.contains("\"stepdown\": 1.25") && set.contains("\"max_passes\": 6"), "{set}");
    let w = new_world();
    project::open(&w, &set).expect("open");
    assert_eq!(ladder_of(&w), (Some(1.25), Some(6)));
    assert_eq!(project::save_text(&w).expect("resave"), set, "byte for byte");
    for bad in [
        set.replacen("\"stepdown\": 1.25", "\"stepdown\": -1.25", 1),
        set.replacen("\"stepdown\": 1.25", "\"stepdown\": 0.0", 1),
        set.replacen("\"max_passes\": 6", "\"max_passes\": 0", 1),
    ] {
        assert!(matches!(project::open(&new_world(), &bad), Err(ProjectError::Corrupt(_))), "must not load: {bad}");
    }
}
