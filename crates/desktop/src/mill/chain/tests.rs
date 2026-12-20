//! Chain ordering, stable identity, invalidation and atomic refusal regressions for CamCraft B3/F1.2.
use super::*;
use crate::{post::Axes, strategy::Strategy, tooling};

fn demo_job() -> Job {
    Job::new(Arc::new(
        crate::surfaces::recognize(&crate::surfaces::demo().meshes).unwrap(),
    ))
}

fn ids(job: &Job) -> Vec<u32> {
    job.plan
        .operations
        .iter()
        .map(|operation| operation.id)
        .collect()
}

fn builds(job: &Job) -> Vec<bool> {
    job.plan
        .operations
        .iter()
        .map(|operation| operation.setup.build)
        .collect()
}

#[test]
fn edit_invalidates_prefix_and_blocked_build_is_atomic() {
    let mut job = demo_job();
    job.apply(Command::Build).unwrap();
    job.apply(Command::Append).unwrap();
    job.apply(Command::Strategy(Strategy::Cross)).unwrap();
    job.apply(Command::Build).unwrap();
    let [first, second]: [u32; 2] = ids(&job).try_into().unwrap();
    job.apply(Command::Activate(first)).unwrap();
    job.apply(Command::Clearance(8.)).unwrap();
    assert_eq!(builds(&job), [false, false]);
    assert!(job.path.is_none() && job.routes.is_empty());
    assert_eq!(job.plan.operations[1].setup.strategy, Strategy::Cross);

    job.apply(Command::Activate(second)).unwrap();
    let undo = job.undo.len();
    let redo = job.redo.len();
    let refusal = job.apply(Command::Build).unwrap_err();
    assert!(refusal.contains("010"), "{refusal}");
    assert_eq!((job.undo.len(), job.redo.len()), (undo, redo));
    assert_eq!(builds(&job), [false, false]);

    job.apply(Command::Undo).unwrap();
    job.apply(Command::Undo).unwrap();
    assert_eq!(builds(&job), [true, true]);
    assert_eq!(job.routes.len(), 2);
    assert!(job.path.is_some());
    job.apply(Command::Redo).unwrap();
    assert_eq!(builds(&job), [false, false]);
    job.apply(Command::Redo).unwrap();
    assert_eq!(builds(&job), [false, false]);
    assert_eq!(job.plan.active, 1);
    assert!(job.routes.is_empty());
}

#[test]
fn reorder_remove_and_append_keep_stable_identity() {
    let mut job = demo_job();
    job.apply(Command::Build).unwrap();
    for strategy in [Strategy::Alternate, Strategy::Cross] {
        job.apply(Command::Append).unwrap();
        job.apply(Command::Strategy(strategy)).unwrap();
        job.apply(Command::Build).unwrap();
    }
    assert_eq!(ids(&job), [1, 2, 3]);
    job.apply(Command::Earlier).unwrap();
    assert_eq!(ids(&job), [1, 3, 2]);
    assert_eq!(builds(&job), [true, false, false]);
    assert_eq!(job.routes.len(), 1);

    job.apply(Command::Remove).unwrap();
    assert_eq!(ids(&job), [1, 2]);
    assert_eq!(job.plan.active, 1);
    assert_eq!(builds(&job), [true, false]);
    job.apply(Command::Append).unwrap();
    assert_eq!(ids(&job), [1, 2, 4]);
    assert_eq!(job.plan.operations[2].id, 4);

    assert!(job.apply(Command::Later).is_err());
    assert!(job.apply(Command::Activate(999)).is_err());
    job.apply(Command::Activate(1)).unwrap();
    assert!(job.apply(Command::Earlier).is_err());
    let mut single = demo_job();
    assert!(single.apply(Command::Remove).is_err());
}

#[test]
fn shared_edits_invalidate_all_and_invalid_shared_changes_are_atomic() {
    let mut job = demo_job();
    job.apply(Command::Build).unwrap();
    job.apply(Command::Append).unwrap();
    job.apply(Command::Build).unwrap();
    let first_route = job.routes[0].path.clone();
    let common_ap = job.setup.cut.ap;
    let current = job.setup.cut;
    let (_, preset) = (0..tooling::tools().len())
        .filter(|&tool| tool != current.tool && tooling::tools()[tool].flat)
        .find_map(|tool| {
            tooling::preset(tool, current.material)
                .ok()
                .filter(|preset| preset.ap != common_ap)
                .map(|preset| (tool, preset))
        })
        .unwrap();
    job.apply(Command::Cut(preset)).unwrap();
    assert!(
        job.plan
            .operations
            .iter()
            .all(|operation| operation.setup.cut.ap == common_ap)
    );
    assert_eq!(job.routes.len(), 1);
    assert!(Arc::ptr_eq(&first_route, &job.routes[0].path));

    let before = job.plan.clone();
    let mut invalid = job.setup.cut;
    invalid.ap = 0.;
    assert!(job.apply(Command::Cut(invalid)).is_err());
    assert_eq!(job.plan, before);
    assert_eq!(job.routes.len(), 1);
    assert!(Arc::ptr_eq(&first_route, &job.routes[0].path));
    assert!(job.apply(Command::Axes(Axes::Five)).is_err());
    assert_eq!(job.plan, before);

    let mut material = job.setup.cut;
    material.material += 1;
    let refusal = job.apply(Command::Cut(material)).unwrap_err();
    assert!(refusal.contains("Материал общий"), "{refusal}");
    assert_eq!(job.plan, before);

    let mut stock = job.setup.stock;
    stock.side_mm += 1.;
    job.apply(Command::Stock(stock)).unwrap();
    assert_eq!(builds(&job), [false, false]);
    assert!(job.routes.is_empty());
}
