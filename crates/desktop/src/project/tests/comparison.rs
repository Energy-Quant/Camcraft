//! Nominal stock regressions from original QA step and wedge prisms and CamCraft's first-part OBJ.
use super::*;
use crate::mill::removal::{Frame, Request};

const STEP: &str = "tests/fixtures/step.stl";
const WEDGE: &str = "tests/fixtures/wedge.stl";
const FIRST_PART: &str = "../../examples/models/first-part.obj";
const TOLERANCE: f64 = 0.05;

fn import(path: &Path) -> mill::Job {
    let doc = crate::data::load(&Source {
        input: Some(path.to_owned()),
        ..Default::default()
    })
    .unwrap();
    let part = surfaces::recognize(&doc.meshes).unwrap();
    mill::Job::new(Arc::new(part))
}

fn fixture(relative: &str) -> mill::Job {
    let mut job = import(&Path::new(env!("CARGO_MANIFEST_DIR")).join(relative));
    job.apply(Command::Stock(StockSpec {
        origin: Origin::Corner,
        side_mm: 0.,
    }))
    .unwrap();
    let mut profile = job.setup.profile;
    profile.work_offset = 3;
    job.apply(Command::Profile(profile)).unwrap();
    job
}

fn frame(job: &mill::Job, step: usize) -> Frame {
    let frame = Request::new(job, step)
        .unwrap()
        .with_comparison(Some(TOLERANCE))
        .compute()
        .unwrap();
    let c = frame.comparison.unwrap();
    assert_eq!(c.tolerance_mm, TOLERANCE);
    assert!(c.fine_pitch > 0. && c.fine_pitch < frame.pitch);
    for d in [c.coarse, c.fine] {
        assert_eq!(d.below_mm3, 0.);
        assert_eq!(d.max_below_mm, 0.);
        assert_eq!(d.unknown_mm2, 0.);
    }
    frame
}

fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() <= 1e-6, "{actual} != {expected}");
}

#[test]
fn offset_step_uncut_has_exact_shelf_excess_on_both_grids() {
    let job = fixture(STEP);
    let ap = job.setup.cut.ap;
    let blank = job.blank().unwrap();
    assert_eq!(
        [blank.origin.x, blank.origin.y, blank.origin.z],
        [170., -25., 19. + ap]
    );
    let uncut = frame(&job, 0);
    let c = uncut.comparison.unwrap();
    near(uncut.pitch, 0.25);
    near(uncut.remaining_mm3, 4000. * (16. + ap));
    near(uncut.removed_mm3, 0.);
    near(c.fine_removed_mm3, 0.);
    // The shifted column on the step edge belongs to the higher shelf.
    near(
        c.shifted.extra_mm3,
        4000. * ap + 15_000. - 0.125 * 50. * 10.,
    );
    near(c.shifted.unknown_mm2, 0.);
    near(c.shifted.outside_mm3, 0.);
    // 80 x 50 stock; only the rightmost 30 x 50 drops from Z19 to Z9.
    for d in [c.coarse, c.fine] {
        near(d.extra_mm3, 4000. * ap + 15_000.);
        near(d.outside_mm3, 0.);
        near(d.max_extra_mm, 10. + ap);
    }
}

#[test]
fn negative_z_wedge_separates_outside_stock_from_top_allowance() {
    let job = fixture(WEDGE);
    let ap = job.setup.cut.ap;
    let uncut = frame(&job, 0);
    let c = uncut.comparison.unwrap();
    // Half the 96 x 72 rectangle has no nominal material, from Z-17 to Z-6.
    for (d, pitch) in [(c.coarse, uncut.pitch), (c.fine, c.fine_pitch)] {
        let boundary = (96. + 72. + 120.) * pitch;
        let inside = d.extra_mm3 / ap;
        let outside = d.outside_mm3 / (11. + ap);
        assert!((inside - 3456.).abs() <= boundary, "{d:?}");
        assert!((outside - 3456.).abs() <= boundary, "{d:?}");
        near(inside + outside, 96. * 72.);
    }
}

#[test]
fn obj_through_bores_are_outside_but_the_lower_shelf_is_excess() {
    let job = fixture(FIRST_PART);
    let ap = job.setup.cut.ap;
    let uncut = frame(&job, 0);
    let c = uncut.comparison.unwrap();
    // Four 6.4 mm square holes through the Z10 shelf, around a 60 x 30 island.
    for (d, pitch) in [(c.coarse, uncut.pitch), (c.fine, c.fine_pitch)] {
        let holes = d.outside_mm3 / (15. + ap);
        assert!((holes - 4. * 6.4 * 6.4).abs() <= 4. * 4. * 6.4 * pitch);
        let shelf = 100. * 60. - 60. * 30. - holes;
        near(d.extra_mm3, 60. * 30. * ap + shelf * (5. + ap));
    }
}

fn same_cut(before: &Frame, after: &Frame) {
    assert_eq!(before.comparison, after.comparison);
    assert_eq!(before.step, after.step);
    assert_eq!(before.total, after.total);
    assert_eq!(before.pitch, after.pitch);
    assert_eq!(before.removed_mm3, after.removed_mm3);
    assert_eq!(before.remaining_mm3, after.remaining_mm3);
    assert_eq!(before.tip, after.tip);
    assert_eq!(before.seconds, after.seconds);
}

fn roundtrip(relative: &str) {
    let mut job = fixture(relative);
    job.apply(Command::Build).unwrap();
    let path = job.path.as_deref().unwrap();
    let total = path.len();
    assert!(total > 1);
    let bytes = mill("QA", &job.part, job.setup).unwrap();
    let Opened::Mill(_, restored) = decode(&bytes).unwrap() else {
        panic!("expected a milling draft");
    };
    assert_eq!(restored.setup, job.setup);
    assert_eq!(restored.path.as_deref(), Some(path));
    assert_eq!(
        restored.part.mesh_bodies().unwrap(),
        job.part.mesh_bodies().unwrap()
    );
    for step in [total / 2, total] {
        let before = frame(&job, step);
        assert_eq!((before.step, before.total), (step, total));
        assert!(before.removed_mm3 > 0.);
        assert!(before.comparison.unwrap().fine_removed_mm3 > 0.);
        let tip = job.blank().unwrap().local(path.moves[step - 1].to);
        assert_eq!(before.tip, Some([tip.x, tip.y, tip.z]));
        same_cut(&before, &frame(&restored, step));
    }
}

#[test]
fn step_replays_half_and_final_comparison_after_decode() {
    roundtrip(STEP);
}

#[test]
fn wedge_replays_half_and_final_comparison_after_decode() {
    roundtrip(WEDGE);
}

#[test]
fn obj_replays_half_and_final_comparison_after_decode() {
    roundtrip(FIRST_PART);
}

#[test]
fn strategy_change_invalidates_cut_undo_rebuilds_and_five_axes_refuses_it() {
    let mut job = fixture(STEP);
    job.apply(Command::Build).unwrap();
    let total = job.motion.unwrap().moves;
    let full = frame(&job, total);
    assert!(full.removed_mm3 > 0.);
    job.apply(Command::Strategy(Strategy::Alternate)).unwrap();
    assert!(job.path.is_none() && job.motion.is_none());
    assert!(Request::new(&job, total).is_err());
    let reset = frame(&job, 0);
    assert_eq!((reset.total, reset.removed_mm3, reset.tip), (0, 0., None));
    assert_ne!(reset.comparison, full.comparison);
    job.apply(Command::Undo).unwrap();
    same_cut(&full, &frame(&job, total));
    job.apply(Command::Axes(Axes::Five)).unwrap();
    assert!(job.path.is_none() && job.motion.is_none());
    assert!(Request::new(&job, total).is_err());
    assert!(Request::new(&job, 0).is_err());
}

fn import_entities(entities: Value) -> mill::Job {
    let dir = std::env::temp_dir().join(format!(
        "camcraft-nominal-{}-{:?}-{}",
        std::process::id(),
        std::thread::current().id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("qa.camproj");
    let project = json!({"version":59, "entities":entities});
    fs::write(&path, serde_json::to_vec(&project).unwrap()).unwrap();
    let job = import(&path);
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
    job
}

#[test]
fn translated_disjoint_steps_keep_gap_and_side_stock_outside_both_bodies() {
    let facets = fixture(STEP).part.mesh_bodies().unwrap().remove(0);
    let mut job = import_entities(json!([
        {"facets":facets, "translation":[0,0,0], "rotation":[0,0,0,1]},
        {"facets":facets, "translation":[5,100,0], "rotation":[0,0,0,1]}
    ]));
    job.apply(Command::Stock(StockSpec {
        origin: Origin::Corner,
        side_mm: 5.,
    }))
    .unwrap();
    let ap = job.setup.cut.ap;
    let uncut = frame(&job, 0);
    let c = uncut.comparison.unwrap();
    // A 95 x 160 blank aligns both translated steps with the 0.5 mm grid.
    near(uncut.pitch, 0.5);
    for d in [c.coarse, c.fine] {
        near(d.extra_mm3, 2. * (4000. * ap + 15_000.));
        near(d.outside_mm3, (95. * 160. - 8000.) * (16. + ap));
    }
}

#[test]
fn imported_open_step_is_inspectable_but_cannot_certify_a_comparison() {
    let mut facets = fixture(STEP).part.mesh_bodies().unwrap().remove(0);
    facets.pop().unwrap();
    let job = import_entities(json!([
        {"facets":facets, "translation":[0,0,0], "rotation":[0,0,0,1]}
    ]));
    assert!(job.part.faces.iter().all(|face| !face.eligible));
    let request = Request::new(&job, 0).unwrap();
    assert!(request.with_comparison(Some(TOLERANCE)).compute().is_err());
}
