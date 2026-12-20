//! Versioned operation-chain round trips and schema refusal cases for CamCraft B3/F1.2.
use super::*;

fn chain_job() -> (
    mill::Job,
    Arc<camcraft_cl::cl::Toolpath>,
    mill::MotionStats,
    u32,
) {
    let mut job = demo();
    job.apply(Command::Build).unwrap();
    job.apply(Command::Append).unwrap();
    job.apply(Command::Strategy(Strategy::Cross)).unwrap();
    job.apply(Command::Build).unwrap();
    let second_path = job.path.clone().unwrap();
    let second_motion = job.motion.unwrap();
    let second_id = job.plan().operations[1].id;
    job.apply(Command::Activate(1)).unwrap();
    (job, second_path, second_motion, second_id)
}

#[test]
fn chain_roundtrip_restores_plan_and_recomputes_inactive_prefix() {
    let (job, second_path, second_motion, second_id) = chain_job();
    let bytes = mill_plan("Цепочка", &job.part, job.plan()).unwrap();
    let file: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(file["version"], json!(2));
    assert!(file["process"]["mill_chain"].is_object());
    let Opened::Mill(_, mut restored) = decode(&bytes).unwrap() else {
        panic!("expected a milling chain")
    };
    assert_eq!(restored.plan(), job.plan());
    assert!(!restored.can_undo() && !restored.can_redo());
    assert_eq!(restored.setup, job.setup);

    restored.apply(Command::Activate(second_id)).unwrap();
    assert_eq!(restored.path.as_deref(), Some(&*second_path));
    assert_eq!(restored.motion, Some(second_motion));
}

#[test]
fn mill_plan_uses_v1_only_for_the_default_single_identity() {
    let single = demo();
    let bytes = mill_plan("Плита", &single.part, single.plan()).unwrap();
    let file: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(file["version"], json!(1));
    assert!(file["process"]["mill"].is_object());

    let mut shortened = demo();
    shortened.apply(Command::Append).unwrap();
    shortened.apply(Command::Remove).unwrap();
    let bytes = mill_plan("Плита", &shortened.part, shortened.plan()).unwrap();
    let file: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(file["version"], json!(2));
    assert!(file["process"]["mill_chain"].is_object());
    let Opened::Mill(_, restored) = decode(&bytes).unwrap() else {
        panic!("expected a milling chain")
    };
    assert_eq!(restored.plan(), shortened.plan());
}

#[test]
fn chain_schema_rejects_bad_identity_active_shared_rows_and_version_mixups() {
    let (job, _, _, _) = chain_job();
    let bytes = mill_plan("Цепочка", &job.part, job.plan()).unwrap();
    let file: Value = serde_json::from_slice(&bytes).unwrap();
    for (pointer, value) in [
        ("/process/mill_chain/operations/1/id", json!(1)),
        ("/process/mill_chain/operations/1/id", json!(0)),
        ("/process/mill_chain/active_id", json!(999)),
        (
            "/process/mill_chain/operations/1/setup/stock/side_mm",
            json!(3.0),
        ),
        ("/process/mill_chain/operations/0/setup/build", json!(false)),
        ("/version", json!(1)),
    ] {
        let mut changed = file.clone();
        *changed.pointer_mut(pointer).unwrap() = value.clone();
        assert!(
            decode(&serde_json::to_vec(&changed).unwrap()).is_err(),
            "{pointer}: {value}"
        );
    }

    let single = demo();
    let v1 = mill("Плита", &single.part, single.setup).unwrap();
    let mut wrong_version: Value = serde_json::from_slice(&v1).unwrap();
    wrong_version["version"] = json!(2);
    assert!(decode(&serde_json::to_vec(&wrong_version).unwrap()).is_err());
}

#[test]
fn step_chain_file_roundtrip_replays_identical_removal() {
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/step.stl");
    let doc = crate::data::load(&Source {
        input: Some(input),
        ..Default::default()
    })
    .unwrap();
    let part = surfaces::recognize(&doc.meshes).unwrap();
    let mut job = mill::Job::new(Arc::new(part));
    job.apply(Command::Build).unwrap();
    job.apply(Command::Append).unwrap();
    job.apply(Command::Strategy(Strategy::Cross)).unwrap();
    job.apply(Command::Build).unwrap();
    let moves = job.motion.unwrap().moves;
    let sample = |j: &mill::Job| {
        mill::removal::Request::new(j, moves / 2)
            .unwrap()
            .with_comparison(Some(0.05))
            .compute()
            .unwrap()
    };
    let before = sample(&job);
    let bytes = mill_plan("Ступень", &job.part, job.plan()).unwrap();
    let dir = std::env::temp_dir().join(format!(
        "camcraft-chain-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("step.ccjob");
    save(&path, &bytes).unwrap();
    assert!(save(&path, &bytes).is_err());
    let Opened::Mill(_, restored) = open(&path).unwrap() else {
        panic!()
    };
    let after = sample(&restored);
    assert_eq!(job.plan(), restored.plan());
    assert_eq!(
        (
            before.comparison,
            before.operation_mm3,
            before.remaining_mm3,
            before.tip
        ),
        (
            after.comparison,
            after.operation_mm3,
            after.remaining_mm3,
            after.tip
        )
    );
    fs::remove_file(&path).unwrap();
    fs::remove_dir(dir).unwrap();
}
