//! #1449: "pre-drilled only" steps the project file to its own version,
//! so that a reader that does not know the key refuses the file instead
//! of dropping the strict choice. Provenance: our own project format.

use super::*;
use camcraft_app::project;

fn version(text: &str) -> u64 {
    serde_json::from_str::<Value>(text).expect("json")["version"].as_u64().expect("version")
}

#[test]
fn pre_drilled_only_steps_the_file_version_and_plain_pre_drilled_entry_keeps_it() {
    let (world, mut h) = world();
    create(&world, &mut h, "P1", "EM-0400-2FL", pocket(true));
    let plain = project::save_text(&world).expect("save plain");
    assert_eq!(version(&plain), u64::from(project::PROJECT_VERSION), "pre-drilled entry alone: no step");
    h.execute(&world, EditOperationParams::new(&world, "P1", only(pocket(true))).expect("edit"));
    let text = project::save_text(&world).expect("save strict");
    assert_eq!(version(&text), u64::from(project::PREDRILLED_ONLY_PROJECT_VERSION), "the strict choice steps the file");
    // This build reads its own step back, byte for byte, with the choice.
    let back = new_world();
    project::open(&back, &text).expect("open");
    assert_eq!(project::save_text(&back).expect("save again"), text, "byte-identical round trip");
    let e = model::find_by_name(&back, "P1").expect("op");
    let read = model::operation_of(&back, &e).and_then(|o| o.params.links().map(|l| l.approach.predrilled_only));
    assert_eq!(read, Some(true));
}

#[test]
fn a_reader_without_the_key_refuses_a_pre_drilled_only_file_by_its_version() {
    // The step stands above each version that a reader without the key
    // accepts: the unconditional version, the v89, v90 and v91 steps, and
    // the v93 retract-feed step of #4719.
    const { assert!(project::PREDRILLED_ONLY_PROJECT_VERSION > project::PROJECT_VERSION) };
    const { assert!(project::PREDRILLED_ONLY_PROJECT_VERSION > project::TRUNNION_MOUNT_PROJECT_VERSION) };
    const { assert!(project::PREDRILLED_ONLY_PROJECT_VERSION > project::CONTOUR_FINISH_PROJECT_VERSION) };
    const { assert!(project::PREDRILLED_ONLY_PROJECT_VERSION > project::MODEL_GROUP_PROJECT_VERSION) };
    const { assert!(project::PREDRILLED_ONLY_PROJECT_VERSION > project::RETRACT_FEED_PROJECT_VERSION) };
    const { assert!(project::NEWEST_PROJECT_VERSION >= project::PREDRILLED_ONLY_PROJECT_VERSION) };
    // A reader refuses a version above its newest: a reader whose newest
    // is v93 sees this file as v94 exactly as this build sees v(newest+1).
    let (world, mut h) = world();
    create(&world, &mut h, "P1", "EM-0400-2FL", only(pocket(true)));
    let text = project::save_text(&world).expect("save");
    let mut doc: Value = serde_json::from_str(&text).expect("json");
    let future = project::NEWEST_PROJECT_VERSION + 1;
    doc["version"] = future.into();
    match project::open(&new_world(), &doc.to_string()) {
        Err(project::ProjectError::UnsupportedVersion(v)) if v == future => {}
        other => panic!("expected UnsupportedVersion({future}), got {other:?}"),
    }
}

/// A 2D Pocket with pre-drilled entry and an explicit retract feed (#4719).
fn fed(mut p: OpParams) -> OpParams {
    if let Some(l) = p.links_mut() {
        l.approach.retract_feed = Some(RETRACT_FEED);
    }
    p
}

const RETRACT_FEED: f64 = 2540.0;

/// The steps are numbers on disk: 93 is the retract feed of #4719, and
/// "pre-drilled only" is 94, the step above it. A file states the highest
/// step of the keys that it holds.
#[test]
fn each_key_steps_the_file_to_its_own_version_and_both_keys_to_the_higher_one() {
    assert_eq!(project::RETRACT_FEED_PROJECT_VERSION, 93);
    assert_eq!(project::PREDRILLED_ONLY_PROJECT_VERSION, 94);
    assert_eq!(project::COARSE_CAUSE_PROJECT_VERSION, 95);
    // #5985: the shared geometry step (v96) stands above the coarse_cause step (v95).
    const { assert!(project::SHARED_GEOMETRY_PROJECT_VERSION > project::COARSE_CAUSE_PROJECT_VERSION) };
    // #5455: the WCS-from-pivot step (v97) stands above the shared geometry step.
    const { assert!(project::WCS_FROM_PIVOT_PROJECT_VERSION > project::SHARED_GEOMETRY_PROJECT_VERSION) };
    assert_eq!(project::NEWEST_PROJECT_VERSION, project::WCS_FROM_PIVOT_PROJECT_VERSION);
    let saved = |p: OpParams| {
        let (world, mut h) = world();
        create(&world, &mut h, "P1", "EM-0400-2FL", p);
        project::save_text(&world).expect("save")
    };
    assert_eq!(version(&saved(pocket(true))), u64::from(project::PROJECT_VERSION), "no key: no step");
    assert_eq!(version(&saved(fed(pocket(true)))), 93, "the retract feed alone keeps its v93");
    assert_eq!(version(&saved(only(pocket(true)))), 94, "pre-drilled only alone is v94");
    assert_eq!(version(&saved(only(fed(pocket(true))))), 94, "both keys: the higher step");
}

/// A file with both keys is v94, and this build reads both keys back.
#[test]
fn a_file_with_the_retract_feed_and_pre_drilled_only_is_v94_and_round_trips_both() {
    let (world, mut h) = world();
    create(&world, &mut h, "P1", "EM-0400-2FL", only(fed(pocket(true))));
    let text = project::save_text(&world).expect("save");
    assert_eq!(version(&text), u64::from(project::PREDRILLED_ONLY_PROJECT_VERSION));
    let doc: Value = serde_json::from_str(&text).expect("json");
    let held = |key: &str| text.matches(&format!("\"{key}\"")).count();
    assert_eq!((held("retract_feed"), held("predrilled_only")), (1, 1), "both keys are written: {doc}");
    let back = new_world();
    project::open(&back, &text).expect("open");
    assert_eq!(project::save_text(&back).expect("save again"), text, "byte-identical round trip");
    let e = model::find_by_name(&back, "P1").expect("op");
    let op = model::operation_of(&back, &e).expect("operation");
    let approach = &op.params.links().expect("links").approach;
    assert!(approach.predrilled && approach.predrilled_only, "the strict choice is read back");
    assert_eq!(approach.retract_feed, Some(RETRACT_FEED), "the retract feed is read back");
}

/// The reader of #4719 alone (its newest version is 93) maps v93 to the
/// project shape and refuses each other number above it. So a v94 file is
/// refused there by its version, and "pre-drilled only" is never dropped.
/// A file with both keys that says 93 would open in that reader with the
/// strict choice lost: the save must never write that number.
#[test]
fn a_file_with_both_keys_never_says_the_retract_feed_version() {
    const { assert!(project::PREDRILLED_ONLY_PROJECT_VERSION > project::RETRACT_FEED_PROJECT_VERSION) };
    let (world, mut h) = world();
    create(&world, &mut h, "P1", "EM-0400-2FL", fed(pocket(true)));
    let fed_only = project::save_text(&world).expect("save fed");
    assert_eq!(version(&fed_only), u64::from(project::RETRACT_FEED_PROJECT_VERSION));
    h.execute(&world, EditOperationParams::new(&world, "P1", only(fed(pocket(true)))).expect("edit"));
    let both = project::save_text(&world).expect("save both");
    assert!(version(&both) > u64::from(project::RETRACT_FEED_PROJECT_VERSION), "the strict choice steps above v93");
    // The strict choice off again: the file returns to the retract-feed step.
    h.execute(&world, EditOperationParams::new(&world, "P1", fed(pocket(true))).expect("edit back"));
    assert_eq!(project::save_text(&world).expect("save fed again"), fed_only);
}

/// v92 was the number of this step before #4719 took v93. No release wrote
/// it, and this build does not read it: a v92 file is refused by its
/// version, with or without the key.
#[test]
fn a_v92_file_is_refused_by_its_version() {
    let (world, mut h) = world();
    create(&world, &mut h, "P1", "EM-0400-2FL", only(pocket(true)));
    let text = project::save_text(&world).expect("save");
    let mut doc: Value = serde_json::from_str(&text).expect("json");
    doc["version"] = 92.into();
    match project::open(&new_world(), &doc.to_string()) {
        Err(project::ProjectError::UnsupportedVersion(92)) => {}
        other => panic!("expected UnsupportedVersion(92), got {other:?}"),
    }
}
