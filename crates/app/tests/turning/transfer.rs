//! #4599 part b2: the Transfer operation hands the part from the setup it belongs to (stage 1,
//! on one work spindle) to another setup on another work spindle (stage 2). It cuts nothing: it
//! generates an empty path that verifies clean, posts the part-transfer record at its place in
//! the program with the two setups' work-spindle numbers, and keeps its fields through a save
//! and a load. Each bad input is refused by name when the operation is made or edited, and the
//! program gate refuses it again after a machine change.
//!
//! Expected values come from the inputs: the spindle numbers are the 1-based places of the
//! setups' work spindles in the machine's list, and every limit is the machine's own number.
//!
//! Gate map (#4599): covers camcraft_app::operation (transfer, the Transfer kind's generate
//! arm), camcraft_app::commands (CreateOperation/EditOperationParams transfer door),
//! camcraft_app::machine (check_ops), camcraft_app::posting (the transfer record),
//! camcraft_app::project (the `transfer` params, v104).
//! Lane shape: all tests here run in seconds.

use flecs_ecs::prelude::World;

use camcraft_app::commands::{
    ActivateSetup, AddTool, ChangeOperationKind, ChangeTool, CreateOperation, CreateSetup, EditOperationParams,
    GenerateOperation, History,
    ImportModel, LoadMachine, SetSetupSpindle, SetSetupWorkOffset, SetSetupWorkholdingRpm, SetStock,
};
use camcraft_app::geometry::{Mesh, Point3, Triangle};
use camcraft_app::machine::{AxisLimits, Machine};
use camcraft_app::model;
use camcraft_app::operation::{Height, OpParams, OpStatus, OpType, SrcRef, TransferOp};
use camcraft_app::post::cnc::Record;
use camcraft_app::schema::Location;
use camcraft_app::tools::{catalog, Tool, TurningData};
use camcraft_post::machine::WorkSpindle;

const TAU: f64 = std::f64::consts::TAU;

/// A plain r 6 bar from z -16 to 28 (the blade suite's bar without its groove).
pub(super) fn bar_mesh() -> Mesh {
    rod_mesh(-16.0, 28.0)
}

/// A plain r 6 rod from z `z0` to `z1`, 16 sides.
pub(super) fn rod_mesh(z0: f64, z1: f64) -> Mesh {
    let v = |j: usize, r: f64, z: f64| {
        let th = TAU * j as f64 / 16.0;
        Point3::new(r * th.cos(), r * th.sin(), z)
    };
    let mut facets = Vec::new();
    for seg in [(0.0, z0), (6.0, z0), (6.0, z1), (0.0, z1)].windows(2) {
        let ((ra, za), (rb, zb)) = (seg[0], seg[1]);
        for j in 0..16 {
            let (a1, a2, b1, b2) = (v(j, ra, za), v(j + 1, ra, za), v(j, rb, zb), v(j + 1, rb, zb));
            if ra <= 1e-12 {
                facets.push(Triangle::new(a1, b2, b1));
            } else if rb <= 1e-12 {
                facets.push(Triangle::new(a1, a2, b2));
            } else {
                facets.push(Triangle::new(a1, a2, b2));
                facets.push(Triangle::new(a1, b2, b1));
            }
        }
    }
    Mesh::from_facets(facets)
}

/// The sub-spindle's own Z travel and the two spindles' speed ceilings.
const Z2_MIN: f64 = 0.0;
const Z2_MAX: f64 = 600.0;
const MAIN_MAX_RPM: f64 = 5000.0;
const SUB_MAX_RPM: f64 = 4000.0;

fn ws(id: &str, max: Option<f64>, z_axis: Option<&str>) -> WorkSpindle {
    WorkSpindle { id: id.to_owned(), max_speed: max, z_axis: z_axis.map(str::to_owned), ..WorkSpindle::default() }
}

/// A lathe whose work spindles are listed in `spindles` order: an extra spindle `aux` first
/// (so the main spindle is number 2 and the sub-spindle number 3), then main, then sub on Z2.
pub(super) fn sub_lathe() -> Machine {
    Machine {
        model: "TestBench sub lathe".to_owned(),
        kind: Some("lathe".to_owned()),
        axes: vec![AxisLimits { name: "Z2".to_owned(), travel: Some((Z2_MIN, Z2_MAX)), ..AxisLimits::default() }],
        work_spindles: vec![
            ws("aux", None, None),
            ws("main", Some(MAIN_MAX_RPM), None),
            ws("sub", Some(SUB_MAX_RPM), Some("Z2")),
        ],
        ..Default::default()
    }
}

fn one_spindle_lathe() -> Machine {
    Machine { work_spindles: vec![ws("main", Some(MAIN_MAX_RPM), None)], ..sub_lathe() }
}

pub(super) fn add_tool(world: &World, history: &mut History, name: &str) {
    let tool = catalog().into_iter().find(|(n, _)| *n == name).map(|(_, t)| t).expect("catalog entry");
    history.execute(world, AddTool::new(world, name, tool).expect("catalog tool"));
}

/// The two-stage document: the bar in bar stock on the sub lathe, setup Main on work spindle
/// `main`, setup Sub on work spindle `sub`, Main active, the parting blade on the rack.
pub(super) fn two_stage_world() -> (World, History) {
    let world = camcraft_app::world::new_world();
    let mut h = History::default();
    h.execute(
        &world,
        SetStock::new(
            &world,
            camcraft_app::stock::StockShape::Cylinder { diameter: 12.0, height: 44.0 },
            Location { pos: Point3::new(0.0, 0.0, -16.0), ..Location::default() },
        )
        .expect("bar stock"),
    );
    h.execute(&world, LoadMachine::new(&world, "sub.mch".into(), Some(sub_lathe())).expect("machine"));
    h.execute(
        &world,
        camcraft_app::commands::SelectPost::new(&world, camcraft_app::schema::PostRef::Named("Fanuc Lathe".into()))
            .expect("lathe post"),
    );
    add_tool(&world, &mut h, "GT-0300");
    h.execute(&world, ImportModel::from_mesh("bar", bar_mesh()));
    h.execute(&world, CreateSetup::new(&world, Some("Main"), None).expect("setup 1"));
    h.execute(&world, CreateSetup::new(&world, Some("Sub"), None).expect("setup 2"));
    h.execute(&world, SetSetupSpindle::new(&world, "Main", Some("main".into())).expect("main spindle"));
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("sub".into())).expect("sub spindle"));
    // Stage 2 has its own part zero: work offset 2 (G55).
    h.execute(&world, SetSetupWorkOffset::new(&world, "Sub", Some(1)).expect("G55"));
    h.execute(&world, ActivateSetup::new(&world, Some("Main")).expect("activate"));
    (world, h)
}

pub(super) fn transfer() -> TransferOp {
    TransferOp {
        to_setup: "Sub".to_owned(),
        sync_rpm: 800.0,
        phase_deg: Some(90.0),
        pickoff_z: 120.0,
        grip_length: 20.0,
        withdraw_z: 450.0,
        seat_check: true,
        sever_check: false,
        unload: true,
        part_off: None,
    }
}

pub(super) fn part_params() -> OpParams {
    OpParams::Part {
        tolerance: 0.05,
        clearance_z: Height::fixed(20.0),
        top_z: Height::fixed(28.0),
        bottom_z: Height::fixed(-10.0),
        stepdown: 0.5,
        feed: 150.0,
        plunge_feed: 60.0,
        bar_load: false,
        bar_advance: 0.0,
        bar_unload: false,
        bar_transfer: false,
        inspect_tol: 0.0,
        kerf: Default::default(),
        picks: Default::default(),
    }
}

pub(super) fn create(world: &World, h: &mut History, name: &str, params: OpParams) {
    h.execute(world, CreateOperation::new(world, name, "GT-0300", SrcRef::Entity("bar".into()), params).expect("create"));
    h.execute(world, GenerateOperation::new(world, name).expect("generate"));
}

pub(super) fn refusal(world: &World, t: TransferOp) -> String {
    match CreateOperation::new(world, "T1", "GT-0300", SrcRef::Entity("bar".into()), OpParams::Transfer(t)) {
        Ok(_) => String::from("<accepted>"),
        Err(e) => e.to_string(),
    }
}

#[test]
fn a_transfer_generates_an_empty_path_that_verifies() {
    let (world, mut h) = two_stage_world();
    create(&world, &mut h, "T1", OpParams::Transfer(transfer()));
    let e = model::find_by_name(&world, "T1").expect("op");
    assert_eq!(camcraft_app::operation::status_of(&world, &e), OpStatus::Ok);
    let cache = model::toolpath_of(&world, &e).expect("cached");
    assert!(cache.path.moves.is_empty(), "a transfer cuts nothing: {:?}", cache.path.moves.len());
    assert!(cache.warnings.is_empty(), "{:?}", cache.warnings);
    let op = model::operation_of(&world, &e).expect("op");
    assert_eq!(op.setup.as_deref(), Some("Main"), "the op joins the active setup, stage 1");
    let gate = camcraft_app::machine::check_document(&world, &sub_lathe()).expect("checks").problems;
    assert!(gate.iter().all(|p| !p.starts_with("T1:")), "{gate:?}");
}

#[test]
fn a_transfer_to_a_missing_or_its_own_setup_is_refused_by_name() {
    let (world, _h) = two_stage_world();
    let err = refusal(&world, TransferOp { to_setup: "Nope".into(), ..transfer() });
    assert!(err.contains("T1") && err.contains("'Nope'") && err.contains("no setup"), "{err}");
    let err = refusal(&world, TransferOp { to_setup: "Main".into(), ..transfer() });
    assert!(err.contains("T1") && err.contains("'Main'") && err.contains("its own setup"), "{err}");
}

#[test]
fn a_transfer_between_setups_on_one_spindle_is_refused_by_name() {
    let (world, mut h) = two_stage_world();
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", Some("main".into())).expect("sub on main"));
    let err = refusal(&world, transfer());
    assert!(
        err.contains("T1: transfer to setup 'Sub' runs on work spindle 'main', the same spindle as setup 'Main'"),
        "{err}"
    );
}

/// A transfer hands the part over inside one machine: a stage-2 setup that mounts another
/// machine is refused by name, with both machine files named.
#[test]
fn a_transfer_to_a_setup_on_another_machine_is_refused_by_name() {
    let (world, mut h) = two_stage_world();
    let other = Machine { model: "TestBench other lathe".to_owned(), ..sub_lathe() };
    h.execute(
        &world,
        camcraft_app::commands::SetSetupMachine::new(&world, "Sub", Some(("other.mch".into(), Some(other))))
            .expect("mount another machine on Sub"),
    );
    let err = refusal(&world, transfer());
    assert!(
        err.contains("T1") && err.contains("'Sub'") && err.contains("other.mch") && err.contains("sub.mch"),
        "{err}"
    );
}

#[test]
fn a_transfer_on_a_one_spindle_machine_is_refused_by_name() {
    let (world, mut h) = two_stage_world();
    h.execute(&world, SetSetupSpindle::new(&world, "Sub", None).expect("sub clears"));
    h.execute(&world, LoadMachine::new(&world, "one.mch".into(), Some(one_spindle_lathe())).expect("machine"));
    let err = refusal(&world, transfer());
    assert!(
        err.contains("T1") && err.contains("TestBench sub lathe") && err.contains("1 work spindle (main)"),
        "{err}"
    );
}

#[test]
fn a_bad_sync_speed_is_refused_by_name() {
    let (world, _h) = two_stage_world();
    for bad in [0.0, -5.0, f64::NAN, f64::INFINITY] {
        let err = refusal(&world, TransferOp { sync_rpm: bad, ..transfer() });
        assert!(err.contains("T1") && err.contains("sync speed"), "{bad}: {err}");
    }
    // Above the sub-spindle's ceiling (4000), under the main's (5000): the sub names itself.
    let err = refusal(&world, TransferOp { sync_rpm: SUB_MAX_RPM + 500.0, ..transfer() });
    assert!(err.contains("T1") && err.contains("4500") && err.contains("'sub'") && err.contains("4000"), "{err}");
    assert!(!err.contains("'main'"), "the main spindle can turn 4500: {err}");
    // At the ceiling is allowed.
    assert_eq!(refusal(&world, TransferOp { sync_rpm: SUB_MAX_RPM, ..transfer() }), "<accepted>");
}

#[test]
fn a_bad_phase_angle_is_refused_by_name() {
    let (world, _h) = two_stage_world();
    for bad in [-0.5, 360.0, 400.0, f64::NAN] {
        let err = refusal(&world, TransferOp { phase_deg: Some(bad), ..transfer() });
        assert!(err.contains("T1") && err.contains("phase"), "{bad}: {err}");
    }
    assert_eq!(refusal(&world, TransferOp { phase_deg: Some(0.0), ..transfer() }), "<accepted>");
    assert_eq!(refusal(&world, TransferOp { phase_deg: Some(359.9), ..transfer() }), "<accepted>");
    assert_eq!(refusal(&world, TransferOp { phase_deg: None, ..transfer() }), "<accepted>", "phase sync off");
}

#[test]
fn a_bad_grip_length_is_refused_by_name() {
    let (world, _h) = two_stage_world();
    for bad in [0.0, -1.0, f64::NAN] {
        let err = refusal(&world, TransferOp { grip_length: bad, ..transfer() });
        assert!(err.contains("T1") && err.contains("grip length"), "{bad}: {err}");
    }
}

#[test]
fn a_pickoff_or_withdraw_outside_the_sub_spindle_travel_is_refused_by_name() {
    let (world, _h) = two_stage_world();
    let err = refusal(&world, TransferOp { pickoff_z: Z2_MAX + 1.0, ..transfer() });
    assert!(err.contains("T1") && err.contains("pick-off Z") && err.contains("601") && err.contains("'Z2'"), "{err}");
    assert!(err.contains("'sub'"), "{err}");
    let err = refusal(&world, TransferOp { withdraw_z: Z2_MIN - 1.0, ..transfer() });
    assert!(err.contains("T1") && err.contains("withdraw Z") && err.contains("-1") && err.contains("'Z2'"), "{err}");
    for bad in [f64::NAN, f64::NEG_INFINITY] {
        let err = refusal(&world, TransferOp { pickoff_z: bad, ..transfer() });
        assert!(err.contains("T1") && err.contains("pick-off Z"), "{err}");
        let err = refusal(&world, TransferOp { withdraw_z: bad, ..transfer() });
        assert!(err.contains("T1") && err.contains("withdraw Z"), "{err}");
    }
    // The travel ends are inside it.
    assert_eq!(refusal(&world, TransferOp { pickoff_z: Z2_MIN, withdraw_z: Z2_MAX, ..transfer() }), "<accepted>");
}

#[test]
fn an_edit_meets_the_same_door() {
    let (world, mut h) = two_stage_world();
    create(&world, &mut h, "T1", OpParams::Transfer(transfer()));
    let err = EditOperationParams::new(&world, "T1", OpParams::Transfer(TransferOp { grip_length: 0.0, ..transfer() }))
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(err.contains("T1") && err.contains("grip length"), "{err}");
    let edit = EditOperationParams::new(&world, "T1", OpParams::Transfer(TransferOp { sync_rpm: 900.0, ..transfer() }));
    assert!(edit.is_ok(), "a sound edit passes");
}

#[test]
fn the_gate_refuses_a_transfer_after_the_machine_loses_its_sub_spindle() {
    let (world, mut h) = two_stage_world();
    create(&world, &mut h, "T1", OpParams::Transfer(transfer()));
    let problems = camcraft_app::machine::check_document(&world, &one_spindle_lathe()).expect("checks").problems;
    assert!(
        problems.iter().any(|p| p.starts_with("T1:") && p.contains("1 work spindle (main)")),
        "{problems:?}"
    );
}

#[test]
fn a_transfer_round_trips_through_the_project_file() {
    let (world, mut h) = two_stage_world();
    create(&world, &mut h, "T1", OpParams::Transfer(transfer()));
    let no_phase = TransferOp { phase_deg: None, seat_check: false, sever_check: true, unload: false, ..transfer() };
    create(&world, &mut h, "T2", OpParams::Transfer(no_phase.clone()));
    let text = camcraft_app::project::save_text(&world).expect("save");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(v["version"], serde_json::json!(104), "a Transfer is the conditional v104 step");
    assert_eq!(text.matches("\"transfer\"").count(), 2, "both ops write the transfer tag");
    let dir = std::env::temp_dir().join(format!("camcraft-4599-b2-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("transfer.camproj");
    std::fs::write(&path, &text).expect("write");
    let back = camcraft_app::world::new_world();
    camcraft_app::project::load(&back, &path).expect("load");
    let params = |w: &World, name: &str| model::find_by_name(w, name).and_then(|e| model::operation_of(w, &e)).map(|o| o.params);
    assert_eq!(params(&back, "T1"), Some(OpParams::Transfer(transfer())));
    assert_eq!(params(&back, "T2"), Some(OpParams::Transfer(no_phase)));
    assert_eq!(camcraft_app::project::save_text(&back).expect("save again"), text, "a second save is the same file");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_transfer_alone_still_steps_the_file_to_v104() {
    // The setups' stated spindles taken out of the file: the Transfer alone keeps the v104 step.
    let (world, mut h) = two_stage_world();
    create(&world, &mut h, "T1", OpParams::Transfer(transfer()));
    let mut v: serde_json::Value = serde_json::from_str(&camcraft_app::project::save_text(&world).expect("save")).expect("json");
    for entity in v["entities"].as_array_mut().expect("entities") {
        if let Some(setup) = entity.get_mut("setup").and_then(|s| s.as_object_mut()) {
            setup.remove("spindle");
        }
    }
    let back = camcraft_app::world::new_world();
    camcraft_app::project::open(&back, &v.to_string()).expect("open");
    let text = camcraft_app::project::save_text(&back).expect("save again");
    assert!(!text.contains("\"spindle\""), "no setup states a spindle");
    let again: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(again["version"], serde_json::json!(104), "the Transfer alone is the v104 step");
}

#[test]
fn the_posted_program_hands_the_part_over_at_the_transfer() {
    // Second review of #4600 (by design): no Part operation ahead of a transfer with no cut (it
    // is refused, see the test below). The hand-off and the release stand at the section's end,
    // and the release opens the giving chuck (`open_from`), which still holds the part.
    let (world, mut h) = two_stage_world();
    create(&world, &mut h, "T1", OpParams::Transfer(transfer()));
    let records = camcraft_app::posting::stream_records(&world).expect("posts");
    let at: Vec<usize> = records.iter().enumerate().filter(|(_, r)| matches!(r, Record::Transfer { .. })).map(|(i, _)| i).collect();
    assert_eq!(at.len(), 1, "one hand-off");
    // main is the 2nd work spindle the machine lists, sub the 3rd.
    assert!(matches!(records[at[0]], Record::Transfer { from: 2, to: 3, .. }), "{:?}", records[at[0]]);
    assert!(
        matches!(records[at[0] + 1], Record::Release(r) if r.from == 2 && r.to == 3 && r.open_from),
        "the release opens the giving chuck: {:?}",
        records[at[0] + 1]
    );
    // The posted text says it too, in the post's own words. Part d changed this check by design:
    // a hand-off is never a comment (decision 4.6), so the words are the machine file's, and
    // `transfer_post` checks them. This machine states none, and its sub-spindle axis Z2 is no
    // one-letter address: the post refuses the hand-off by name.
    let path = std::env::temp_dir().join(format!("camcraft-4599-b2-{}.nc", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let err = camcraft_app::posting::post_setup(&world, &path).err().unwrap_or_default();
    assert!(err.contains("part transfer 2->3") && err.contains("'sub'"), "{err}");
    let _ = std::fs::remove_file(&path);
}

/// The workholding lines of the program gate (#1031's clause).
fn chuck_lines(world: &World) -> Vec<String> {
    camcraft_app::posting::verification_gate(world).into_iter().filter(|p| p.contains("workholding")).collect()
}

#[test]
fn a_sync_speed_over_the_giving_chucks_limit_is_refused_by_name() {
    // #4600 quick pass item 1: the sync speed, not the blade's catalog rpm (GT-0300 states
    // 2000), is the number the workholding limit judges.
    let (world, mut h) = two_stage_world();
    create(&world, &mut h, "T1", OpParams::Transfer(transfer()));
    assert!(chuck_lines(&world).is_empty(), "no stated limit states no problem");
    h.execute(&world, SetSetupWorkholdingRpm::new(&world, "Main", Some(600.0)).expect("limit"));
    let lines = chuck_lines(&world);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("T1:"), "{:?}", lines[0]);
    assert!(lines[0].contains("800") && lines[0].contains("600") && lines[0].contains("workholding"), "{:?}", lines[0]);
    assert!(lines[0].contains("transfer's sync speed"), "the fix names the sync speed: {:?}", lines[0]);
}

#[test]
fn a_sync_speed_over_the_receiving_chucks_limit_is_refused_by_name() {
    // The giving setup states no limit, so the section's own reading skips the operation;
    // the receiving clause still judges the sync speed against `to_setup`'s limit.
    let (world, mut h) = two_stage_world();
    create(&world, &mut h, "T1", OpParams::Transfer(transfer()));
    h.execute(&world, SetSetupWorkholdingRpm::new(&world, "Sub", Some(600.0)).expect("limit"));
    let lines = chuck_lines(&world);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("T1:") && lines[0].contains("800") && lines[0].contains("600"), "{:?}", lines[0]);
    assert!(lines[0].contains("'Sub'") && lines[0].contains("receiving"), "{:?}", lines[0]);
}

#[test]
fn a_sync_speed_over_the_blades_turning_max_is_refused_by_name() {
    // The machine's turning-max check reads the same one answer: a blade whose turning max
    // is 1500 refuses a transfer that syncs at 3500.
    let (world, mut h) = two_stage_world();
    let (_, tool) = catalog().into_iter().find(|(n, _)| *n == "GT-0300").expect("catalog entry");
    let blade =
        Tool { rpm: 1500.0, turning: Some(TurningData { vc: 170.0, feed_per_rev: 0.2, max_rpm: Some(1500.0) }), ..tool };
    h.execute(&world, ChangeTool::new(&world, "GT-0300", blade).expect("blade"));
    create(&world, &mut h, "T1", OpParams::Transfer(TransferOp { sync_rpm: 3500.0, ..transfer() }));
    let problems = camcraft_app::machine::check_document(&world, &sub_lathe()).expect("checks").problems;
    assert!(
        problems
            .iter()
            .any(|p| p.starts_with("T1:") && p.contains("3500") && p.contains("1500") && p.contains("turning max")),
        "{problems:?}"
    );
}

#[test]
fn a_transfer_refuses_a_per_operation_spindle_speed() {
    // #4600 quick pass item 2: the override door closes on a Transfer - it turns at its
    // sync speed and cannot carry its own spindle speed.
    let (world, _h) = two_stage_world();
    let err = CreateOperation::with_spindle_rpm(
        &world,
        "T1",
        "GT-0300",
        SrcRef::Entity("bar".into()),
        OpParams::Transfer(transfer()),
        Some(900.0),
        false,
    )
    .err()
    .expect("refused")
    .to_string();
    assert!(err.contains("Transfer") && err.contains("sync speed"), "{err}");
}

#[test]
fn an_edit_to_a_transfer_refuses_a_kept_spindle_speed() {
    // The same door on the retype that keeps an override: a Part with an
    // override cannot become a Transfer (#4600 quick pass item 2).
    let (world, mut h) = two_stage_world();
    h.execute(
        &world,
        CreateOperation::with_spindle_rpm(
            &world,
            "P1",
            "GT-0300",
            SrcRef::Entity("bar".into()),
            part_params(),
            Some(1200.0),
            false,
        )
        .expect("part with an override"),
    );
    let err = ChangeOperationKind::new(&world, "P1", OpType::Transfer.ordinal())
        .err()
        .expect("refused")
        .to_string();
    assert!(err.contains("Transfer") && err.contains("sync speed"), "{err}");
}
