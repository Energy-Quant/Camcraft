//! #4599 part b1: a setup states the work spindle it runs on. `SetSetupSpindle` writes it as
//! one undo step and refuses a spindle the setup's machine does not state; the program gate
//! refuses an operation whose setup names a spindle its machine lacks; the project file keeps
//! the field (the conditional v104 step: only a file that states a spindle says 104) and refuses
//! an empty id as corrupt.
//!
//! Gate map (#4599): covers camcraft_app::commands (setup_spindle), camcraft_app::setup_spindle,
//! camcraft_app::machine (check_ops), camcraft_app::project (setup spindle, v104).

use camcraft_app::commands::{CreateSetup, History, LoadMachine, SetSetupSpindle};
use camcraft_app::machine::Machine;
use camcraft_app::project;
use camcraft_post::machine::WorkSpindle;
use flecs_ecs::prelude::World;

fn lathe(ids: &[&str]) -> Machine {
    lathe_of("lathe", ids)
}

fn lathe_of(kind: &str, ids: &[&str]) -> Machine {
    Machine {
        model: "TestBench sub lathe".to_owned(),
        kind: Some(kind.to_owned()),
        work_spindles: ids.iter().map(|id| WorkSpindle { id: (*id).to_owned(), ..WorkSpindle::default() }).collect(),
        ..Default::default()
    }
}

fn doc(ids: &[&str]) -> (World, History) {
    doc_on(lathe(ids))
}

fn doc_on(machine: Machine) -> (World, History) {
    let world = camcraft_app::world::new_world();
    let mut h = History::default();
    h.execute(&world, LoadMachine::new(&world, "sub.mch".into(), Some(machine)).expect("machine"));
    h.execute(&world, CreateSetup::new(&world, Some("Main"), None).expect("setup 1"));
    h.execute(&world, CreateSetup::new(&world, Some("Sub"), None).expect("setup 2"));
    (world, h)
}

fn spindle(world: &World, setup: &str) -> Option<String> {
    camcraft_app::setup::def_of(world, setup).and_then(|d| d.spindle)
}

#[test]
fn a_setup_states_its_work_spindle_as_one_undo_step() {
    let (world, mut h) = doc(&["main", "sub"]);
    assert_eq!(spindle(&world, "Sub"), None);
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    assert_eq!(spindle(&world, "Sub").as_deref(), Some("sub"));
    h.undo(&world);
    assert_eq!(spindle(&world, "Sub"), None);
    h.redo(&world);
    assert_eq!(spindle(&world, "Sub").as_deref(), Some("sub"));
    let again = SetSetupSpindle::new(&world, "Sub", Some("sub".into()));
    assert!(again.is_err(), "a no-op is refused");
}

#[test]
fn a_spindle_the_machine_does_not_state_is_refused_by_name() {
    let (world, _h) = doc(&["main"]);
    let err = SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect_err("refused").to_string();
    assert!(err.contains("sub") && err.contains("TestBench sub lathe") && err.contains("main"), "{err}");
    let err = SetSetupSpindle::new(&world, "Sub", Some(String::new())).expect_err("empty").to_string();
    assert!(err.contains("work spindle"), "{err}");
    assert!(SetSetupSpindle::new(&world, "Nope", Some("main".into())).is_err(), "unknown setup");
}

#[test]
fn the_gate_refuses_a_setup_on_a_spindle_its_machine_lacks() {
    let (world, mut h) = doc(&["main", "sub"]);
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    let ok = camcraft_app::setup_spindle::problems(&world, "Sub", &lathe(&["main", "sub"]));
    assert!(ok.is_empty(), "{ok:?}");
    let bad = camcraft_app::setup_spindle::problems(&world, "Sub", &lathe(&["main"]));
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("Sub") && bad[0].contains("'sub'") && bad[0].contains("TestBench sub lathe"), "{bad:?}");
}

#[test]
fn the_project_file_keeps_the_spindle_and_refuses_an_empty_id() {
    let (world, mut h) = doc(&["main", "sub"]);
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    let text = project::save_text(&world).expect("save");
    assert!(text.contains("\"spindle\": \"sub\""), "the setup row writes the spindle");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(v["version"], serde_json::json!(104), "a stated spindle is the conditional v104 step");
    let dir = std::env::temp_dir().join(format!("camcraft-4599-b1-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("sub.camproj");
    std::fs::write(&path, &text).expect("write");
    let back = camcraft_app::world::new_world();
    project::load(&back, &path).expect("load");
    assert_eq!(spindle(&back, "Sub").as_deref(), Some("sub"));
    assert_eq!(spindle(&back, "Main"), None);
    let corrupt = text.replace("\"spindle\": \"sub\"", "\"spindle\": \"\"");
    std::fs::write(&path, corrupt).expect("write");
    let err = project::load(&camcraft_app::world::new_world(), &path).expect_err("corrupt").to_string();
    assert!(err.contains("spindle"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_that_states_no_spindle_keeps_the_ordinary_version() {
    // Two work spindles on the machine, but no setup states one and no Transfer: no v104 step.
    let (world, mut h) = doc(&["main", "sub"]);
    let text = project::save_text(&world).expect("save");
    assert!(!text.contains("\"spindle\""), "no setup writes the key");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(v["version"], serde_json::json!(project::PROJECT_VERSION), "the unconditional version");
    // Stating one steps the file to v104; clearing it steps it back.
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    let v: serde_json::Value = serde_json::from_str(&project::save_text(&world).expect("save")).expect("json");
    assert_eq!(v["version"], serde_json::json!(104));
    h.undo(&world);
    let v: serde_json::Value = serde_json::from_str(&project::save_text(&world).expect("save")).expect("json");
    assert_eq!(v["version"], serde_json::json!(project::PROJECT_VERSION), "back to the unconditional version");
}

#[test]
fn a_spindle_file_reads_here_and_a_newer_version_stays_refused() {
    let (world, mut h) = doc(&["main", "sub"]);
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    let text = project::save_text(&world).expect("save");
    let back = camcraft_app::world::new_world();
    project::open(&back, &text).expect("this build reads v104");
    assert_eq!(spindle(&back, "Sub").as_deref(), Some("sub"));
    // A reader without the step (v101 is the newest before it) refuses a v104 file by its
    // version; this build refuses anything past its own newest step the same way.
    let mut newer: serde_json::Value = serde_json::from_str(&text).expect("json");
    newer["version"] = serde_json::json!(project::NEWEST_PROJECT_VERSION + 1);
    let err = project::open(&camcraft_app::world::new_world(), &newer.to_string()).expect_err("newer refused");
    assert!(
        matches!(err, project::ProjectError::UnsupportedVersion(v) if v == project::NEWEST_PROJECT_VERSION + 1),
        "{err}"
    );
    assert_eq!(project::NEWEST_PROJECT_VERSION, 104, "v104 is the newest step this build reads");
}

/// A 2D Pocket with an explicit retract feed (#4719's conditional step).
fn pocket_with_retract_feed() -> camcraft_app::operation::OpParams {
    pocket_with(camcraft_app::links::Approach {
        plunge_height: 1.0,
        retract_feed: Some(2540.0),
        ..camcraft_app::links::Approach::DEFAULT
    })
}

/// A 2D Pocket that asks "pre-drilled only" (#1449's conditional step).
fn pocket_pre_drilled_only() -> camcraft_app::operation::OpParams {
    pocket_with(camcraft_app::links::Approach {
        plunge_height: 1.0,
        predrilled: true,
        predrilled_only: true,
        ..camcraft_app::links::Approach::DEFAULT
    })
}

/// A 2D Pocket over the boss with `approach` for its links.
fn pocket_with(approach: camcraft_app::links::Approach) -> camcraft_app::operation::OpParams {
    use camcraft_app::links::{Link, Links};
    use camcraft_app::operation::{Height, OpParams};
    OpParams::Pocket {
        floor_stock: 0.0,
        stepover: 3.0,
        stock_to_leave: 0.0,
        clearance_z: Height::fixed(10.0),
        retract_z: Some(Height::fixed(5.0)),
        top_z: Height::fixed(0.0),
        bottom_z: Height::fixed(-5.0),
        stepdown: 2.5,
        feed: 800.0,
        plunge_feed: 200.0,
        climb: true,
        strategy: camcraft_app::machining2d::PocketStrategy::Zigzag,
        optimal_load: 0.2,
        entry: camcraft_app::machining3d::Entry3D::Plunge,
        helix_radius: 1.5,
        blend_turns: false,
        blend_radius: None,
        links: Links {
            level: Link::Clearance,
            pass: Link::Retract,
            approach,
            ..Links::PLANAR
        },
        tilt: None,
        rest: Default::default(),
        corner_relief: Default::default(),
        pass_start: Default::default(),
        picks: Default::default(),
    }
}

#[test]
fn a_spindle_file_that_also_holds_a_retract_feed_says_the_sub_spindle_step() {
    // A save writes the highest step a file holds. The sub-spindle step must stand above
    // the retract-feed step, or a reader whose newest step is the retract feed would open
    // the file and drop the setup's spindle.
    steps_above(pocket_with_retract_feed(), project::RETRACT_FEED_PROJECT_VERSION);
}

#[test]
fn a_spindle_file_that_also_asks_pre_drilled_only_says_the_sub_spindle_step() {
    // The same for #1449's "pre-drilled only" step: a reader whose newest step is that one
    // must refuse a spindle file that also holds the choice.
    steps_above(pocket_pre_drilled_only(), project::PREDRILLED_ONLY_PROJECT_VERSION);
}

#[test]
fn a_spindle_file_that_also_holds_a_manual_load_says_the_sub_spindle_step() {
    // The same for main's v102 step (#7127, the manual-load tool): a reader whose newest step
    // is v102 must refuse a spindle file that also holds a manual-load tool, rather than read
    // it and drop the tool's mark or the setup's spindle.
    use camcraft_app::commands::AddTool;
    let (world, mut h) = doc(&["main", "sub"]);
    let (tool_name, tool) = camcraft_app::tools::catalog()
        .into_iter()
        .find(|(n, _)| *n == "EM-0600-4FL")
        .expect("catalog tool");
    let manual = camcraft_app::tools::Tool { manual_load: true, ..tool };
    h.execute(&world, AddTool::new(&world, tool_name, manual).expect("tool"));
    let alone: serde_json::Value = serde_json::from_str(&project::save_text(&world).expect("save")).expect("json");
    assert_eq!(alone["version"], serde_json::json!(project::MANUAL_LOAD_PROJECT_VERSION), "the manual-load tool's own step");
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    let text = project::save_text(&world).expect("save");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    let written = v["version"].as_u64().expect("version");
    assert_eq!(written, u64::from(project::SUB_SPINDLE_PROJECT_VERSION), "a stated spindle says the sub-spindle step");
    assert!(
        written > u64::from(project::MANUAL_LOAD_PROJECT_VERSION),
        "v{written} must stand above v102, or a v102 reader drops the spindle"
    );
    let back = camcraft_app::world::new_world();
    project::open(&back, &text).expect("this build reads both");
    assert_eq!(spindle(&back, "Sub").as_deref(), Some("sub"));
    let tool_back = camcraft_app::model::find_by_name(&back, tool_name).and_then(|e| camcraft_app::model::tool_of(&back, &e));
    assert!(tool_back.is_some_and(|t| t.manual_load), "the manual-load mark survives the file");
}

/// A file holding `pocket` says `step`; stating a spindle steps it to the sub-spindle
/// step, above `step`, and this build reads it back with the spindle.
fn steps_above(pocket: camcraft_app::operation::OpParams, step: u32) {
    use camcraft_app::commands::{AddTool, CreateOperation, ImportModel};
    use camcraft_app::geometry::{Point3, cube};
    use camcraft_app::operation::SrcRef;
    let (world, mut h) = doc_on(lathe_of("mill-turn", &["main", "sub"]));
    let (tool_name, tool) = camcraft_app::tools::catalog()
        .into_iter()
        .find(|(n, _)| *n == "EM-0600-4FL")
        .expect("catalog tool");
    h.execute(&world, AddTool::new(&world, tool_name, tool).expect("tool"));
    h.execute(&world, ImportModel::from_mesh("boss", cube(Point3::new(15.0, 10.0, -10.0), Point3::new(25.0, 20.0, 0.0))));
    h.execute(
        &world,
        CreateOperation::new(&world, "P1", "EM-0600-4FL", SrcRef::Entity("boss".into()), pocket).expect("pocket"),
    );
    let alone: serde_json::Value = serde_json::from_str(&project::save_text(&world).expect("save")).expect("json");
    assert_eq!(alone["version"], serde_json::json!(step), "the pocket's own step");
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("set"));
    let text = project::save_text(&world).expect("save");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    let written = v["version"].as_u64().expect("version");
    assert_eq!(written, u64::from(project::SUB_SPINDLE_PROJECT_VERSION), "a stated spindle says the sub-spindle step");
    assert!(written > u64::from(step), "v{written} must stand above v{step}, or a v{step} reader drops the spindle");
    let back = camcraft_app::world::new_world();
    project::open(&back, &text).expect("this build reads both");
    assert_eq!(spindle(&back, "Sub").as_deref(), Some("sub"));
}
