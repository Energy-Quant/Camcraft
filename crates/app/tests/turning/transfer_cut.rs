//! #4599 part b3: a Transfer operation that owns its part-off cut. The transfer generates the
//! cut with the Part law (the same moves as a Part operation with the same numbers and no
//! signals), the posted section carries the part-transfer record before the first motion of the
//! cut (the receiving spindle grips before the blade cuts), a bad cut number is refused by name
//! with the transfer's name, an edit of a cut number marks the path stale, and the project file
//! keeps the cut exactly.
//!
//! Expected values come from the inputs and closed form: the plain r 6 bar, the 3 mm blade
//! (GT-0300) and the parting plane at z -10 put the kerf at z -13..-10, so the blade centre is
//! at z -11.5, the 6 mm column at a 0.5 stepdown is 12 rungs, and the last rung stands on the
//! axis (radius 0) - the cut goes through the bar.
//!
//! Gate map (#4599): covers camcraft_app::operation (transfer, job, stamp, the Part law through
//! the transfer), camcraft_app::commands (CreateOperation/EditOperationParams transfer door),
//! camcraft_app::posting (the transfer record place, the blade corner), camcraft_app::project
//! (the `part_off` object, v104).
//! Lane shape: all tests here run in seconds.

use flecs_ecs::prelude::World;

use camcraft_app::cl::MoveKind;
use camcraft_app::commands::{CreateOperation, EditOperationParams, History};
use camcraft_app::model;
use camcraft_app::operation::{Height, HeightReference, OpParams, OpStatus, PartOffCut, SrcRef, TransferOp};
use camcraft_app::post::cnc::Record;
use camcraft_app::schema::Toolpath;

use super::turning_transfer::{create, part_params, refusal, transfer, two_stage_world};

/// The Part operation's cut numbers, as the transfer's own cut.
fn cut() -> PartOffCut {
    PartOffCut::from_part(&part_params()).expect("the Part params carry a cut")
}

fn with_cut() -> TransferOp {
    TransferOp { part_off: Some(cut()), ..transfer() }
}

fn cache(world: &World, name: &str) -> Toolpath {
    model::find_by_name(world, name).and_then(|e| model::toolpath_of(world, &e)).expect("cached")
}

fn status(world: &World, name: &str) -> OpStatus {
    let e = model::find_by_name(world, name).expect("op");
    camcraft_app::operation::status_of(world, &e)
}

/// A document with one operation, generated: the Part, or the Transfer with its cut.
fn one_op(name: &str, params: OpParams) -> (World, History) {
    let (world, mut h) = two_stage_world();
    create(&world, &mut h, name, params);
    (world, h)
}

#[test]
fn a_transfer_with_a_cut_generates_what_the_part_law_generates() {
    let (part_world, _h) = one_op("P1", part_params());
    let (world, _h2) = one_op("T1", OpParams::Transfer(with_cut()));
    assert_eq!(status(&world, "T1"), OpStatus::Ok);
    let (part, ours) = (cache(&part_world, "P1"), cache(&world, "T1"));
    assert!(!ours.path.moves.is_empty(), "a transfer with a cut cuts");
    assert_eq!(ours.path.moves, part.path.moves, "the Part law's own moves");
    assert_eq!(ours.warnings, part.warnings);
    let params = OpParams::Transfer(with_cut());
    assert!(!camcraft_app::operation::transfer::cuts_nothing(&params), "a transfer with a cut cuts");
    assert!(camcraft_app::operation::transfer::cuts_nothing(&OpParams::Transfer(transfer())));
}

#[test]
fn the_owned_cut_goes_through_the_bar_at_the_kerf() {
    let (world, _h) = one_op("T1", OpParams::Transfer(with_cut()));
    let path = cache(&world, "T1").path;
    let feeds: Vec<_> = path.moves.iter().filter(|m| m.kind == MoveKind::Feed).collect();
    // The 6 mm column of the r 6 bar at a 0.5 stepdown.
    assert_eq!(feeds.len(), 12, "{feeds:?}");
    // The 3 mm kerf stands on the chuck side of the plane at z -10: its centre is z -11.5.
    for m in &feeds {
        assert!((m.to.z + 11.5).abs() < 1e-9, "one centre at the kerf: {m:?}");
    }
    let last = feeds.last().expect("a last rung");
    assert!(last.to.x.hypot(last.to.y) < 1e-9, "the last rung stands on the axis: {:?}", last.to);
}

#[test]
fn the_transfer_record_comes_before_the_cut() {
    let (part_world, _h) = one_op("P1", part_params());
    let (world, _h2) = one_op("T1", OpParams::Transfer(with_cut()));
    let records = camcraft_app::posting::stream_records(&world).expect("posts");
    let at: Vec<usize> =
        records.iter().enumerate().filter(|(_, r)| matches!(r, Record::Transfer { .. })).map(|(i, _)| i).collect();
    assert_eq!(at.len(), 1, "one hand-off");
    assert!(matches!(records[at[0]], Record::Transfer { from: 2, to: 3, .. }), "{:?}", records[at[0]]);
    let begin = records.iter().position(|r| matches!(r, Record::Section { begin: true })).expect("a section");
    let first_move = records.iter().position(|r| matches!(r, Record::Move(_))).expect("the cut's moves");
    let first_cut = records.iter().position(|r| matches!(r, Record::Move(m) if m.feed.is_some())).expect("a feed");
    // Second review of #4600 (by design): the blade approaches first, then the receiving spindle
    // grips, then the blade cuts.
    assert!(begin < first_move && first_move < at[0] && at[0] + 1 == first_cut, "approach, grip, then cut: {records:?}");
    // The posted motion is the Part's: the blade's touched-off corner, not its centre.
    let moves = |r: &[Record]| -> Vec<String> {
        r.iter().filter(|x| matches!(x, Record::Move(_))).map(|x| format!("{x:?}")).collect()
    };
    let part_records = camcraft_app::posting::stream_records(&part_world).expect("the Part posts");
    assert_eq!(moves(&records), moves(&part_records));
}

#[test]
fn a_bad_cut_number_is_refused_by_name() {
    let (world, _h) = two_stage_world();
    let bad = |c: PartOffCut| refusal(&world, TransferOp { part_off: Some(c), ..transfer() });
    for (field, err) in [
        ("stepdown", bad(PartOffCut { stepdown: 0.0, ..cut() })),
        ("feed", bad(PartOffCut { feed: f64::NAN, ..cut() })),
        ("plunge feed", bad(PartOffCut { plunge_feed: -1.0, ..cut() })),
        ("tolerance", bad(PartOffCut { tolerance: 0.0, ..cut() })),
        ("Parting Plane Z", bad(PartOffCut { bottom_z: Height::fixed(f64::NAN), ..cut() })),
    ] {
        assert!(err.contains("T1") && err.contains("part-off cut") && err.contains(field), "{field}: {err}");
    }
    let mut kerf = cut().kerf;
    kerf.back_stock = -1.0;
    let err = bad(PartOffCut { kerf, ..cut() });
    assert!(err.contains("T1") && err.contains("part-off cut"), "{err}");
    assert_eq!(bad(cut()), "<accepted>");
}

#[test]
fn an_edit_of_a_cut_number_marks_the_path_stale() {
    let (world, mut h) = one_op("T1", OpParams::Transfer(with_cut()));
    assert_eq!(status(&world, "T1"), OpStatus::Ok);
    let edited = TransferOp { part_off: Some(PartOffCut { stepdown: 0.4, ..cut() }), ..transfer() };
    h.execute(&world, EditOperationParams::new(&world, "T1", OpParams::Transfer(edited)).expect("edit"));
    assert_eq!(status(&world, "T1"), OpStatus::Stale, "a new stepdown is a new cut");
    h.undo(&world);
    assert_eq!(status(&world, "T1"), OpStatus::Ok, "undo puts the cut back");
    let mut kerf = cut().kerf;
    kerf.back_stock = 0.2;
    let edited = TransferOp { part_off: Some(PartOffCut { kerf, ..cut() }), ..transfer() };
    h.execute(&world, EditOperationParams::new(&world, "T1", OpParams::Transfer(edited)).expect("edit"));
    assert_eq!(status(&world, "T1"), OpStatus::Stale, "a new back stock is a new cut");
    // The stamp itself reads every cut number: a cache made for one cut is not the cache of another.
    let src = SrcRef::Entity("bar".into());
    let stamp = |t: TransferOp| {
        camcraft_app::operation::current_stamp(&world, "GT-0300", &src, &OpParams::Transfer(t), "T1", Some("Main"))
    };
    let base = stamp(with_cut());
    assert!(base.is_some(), "the cut stamps");
    for other in [
        TransferOp { part_off: Some(PartOffCut { stepdown: 0.4, ..cut() }), ..transfer() },
        TransferOp { part_off: Some(PartOffCut { plunge_feed: 61.0, ..cut() }), ..transfer() },
        TransferOp { part_off: Some(PartOffCut { bottom_z: Height::fixed(-9.0), ..cut() }), ..transfer() },
        TransferOp { part_off: Some(PartOffCut { kerf, ..cut() }), ..transfer() },
        transfer(),
    ] {
        assert_ne!(stamp(other.clone()), base, "{other:?}");
    }
}

#[test]
fn the_project_file_keeps_the_cut_exactly() {
    let (world, mut h) = two_stage_world();
    let mut kerf = cut().kerf;
    kerf.kept = camcraft_app::turning::PartKept::Chuck;
    kerf.back_stock = 0.25;
    let odd = PartOffCut {
        clearance_z: Height::of(HeightReference::TopOfStock, 12.5),
        tolerance: 0.03,
        stepdown: 0.7,
        feed: 140.0,
        plunge_feed: 55.0,
        kerf,
        ..cut()
    };
    let t1 = TransferOp { part_off: Some(odd), ..transfer() };
    h.execute(
        &world,
        CreateOperation::new(&world, "T1", "GT-0300", SrcRef::Entity("bar".into()), OpParams::Transfer(t1.clone()))
            .expect("create"),
    );
    create(&world, &mut h, "T2", OpParams::Transfer(transfer()));
    let text = camcraft_app::project::save_text(&world).expect("save");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(v["version"], serde_json::json!(104), "no further version step");
    assert_eq!(text.matches("\"part_off\"").count(), 1, "only the op with a cut writes the key");
    let dir = std::env::temp_dir().join(format!("camcraft-4599-b3-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("transfer-cut.camproj");
    std::fs::write(&path, &text).expect("write");
    let back = camcraft_app::world::new_world();
    camcraft_app::project::load(&back, &path).expect("load");
    let params = |w: &World, name: &str| model::find_by_name(w, name).and_then(|e| model::operation_of(w, &e)).map(|o| o.params);
    assert_eq!(params(&back, "T1"), Some(OpParams::Transfer(t1)));
    assert_eq!(params(&back, "T2"), Some(OpParams::Transfer(transfer())), "no key loads as no cut");
    assert_eq!(camcraft_app::project::save_text(&back).expect("save again"), text, "a second save is the same file");
    let _ = std::fs::remove_dir_all(&dir);
}
