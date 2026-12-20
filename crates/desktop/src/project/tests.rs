//! Round trips and refusal cases for CamCraft Studio's self-contained draft format.
use super::*;
use crate::{
    mill::{Command, Origin, StockSpec},
    post::{Axes, Process as PostProcess, Profile},
    strategy::Strategy,
    types::Source,
};
use serde_json::{Value, json};
use std::fs;

fn demo() -> mill::Job {
    let model = surfaces::demo();
    mill::Job::new(Arc::new(surfaces::recognize(&model.meshes).unwrap()))
}

#[test]
fn built_plate_recomputes_selected_strategy_and_keeps_edited_cut() {
    let mut job = demo();
    let mut cut = job.setup.cut;
    cut.material = 1;
    cut.coolant = 1;
    cut.ae = 2.125;
    cut.plunge_pct = 17.5;
    cut.fz *= 0.89;
    job.apply(Command::Cut(cut)).unwrap();
    job.apply(Command::Strategy(Strategy::Alternate)).unwrap();
    job.apply(Command::Clearance(12.5)).unwrap();
    job.apply(Command::Stock(StockSpec {
        side_mm: 2.25,
        origin: Origin::Corner,
    }))
    .unwrap();
    let mut accessories = job.setup.accessories;
    accessories.outline = true;
    accessories.plane = true;
    accessories.offset = 2.5;
    job.apply(Command::Accessories(accessories)).unwrap();
    job.apply(Command::Build).unwrap();
    let bytes = mill("Плита", &job.part, job.setup).unwrap();
    let Opened::Mill(doc, restored) = decode(&bytes).unwrap() else {
        panic!("expected a milling draft")
    };
    assert_eq!(doc.name, "Плита");
    assert!(doc.history.is_none() && !doc.has_machine);
    assert_eq!(restored.setup, job.setup);
    assert_eq!(restored.setup.clearance_mm, 12.5);
    assert_eq!(restored.motion, Some(job.motion.unwrap()));
    assert_eq!(restored.path.as_deref(), Some(job.path.as_deref().unwrap()));
    assert_eq!(
        restored.blank().unwrap().origin,
        job.blank().unwrap().origin
    );
    assert_eq!(
        restored.part.mesh_bodies().unwrap(),
        job.part.mesh_bodies().unwrap()
    );
    assert_eq!(restored.seconds, job.seconds);
    assert!(restored.segments > 0);
    let overlay = restored.overlay.as_ref().unwrap();
    assert_eq!(overlay.cuts, job.overlay.as_ref().unwrap().cuts);
    assert_eq!(overlay.links, job.overlay.as_ref().unwrap().links);
    assert_eq!(overlay.approaches, job.overlay.as_ref().unwrap().approaches);
    assert!(!overlay.construction.is_empty());
    assert!(!restored.can_undo() && !restored.can_redo());
}

#[test]
fn missing_legacy_stock_and_clearance_default_but_unknown_fields_still_fail() {
    let mut job = demo();
    job.apply(Command::Build).unwrap();
    let data = mill("Плита", &job.part, job.setup).unwrap();
    let mut file: Value = serde_json::from_slice(&data).unwrap();
    let setup = file["process"]["mill"]["setup"].as_object_mut().unwrap();
    assert_eq!(setup.remove("clearance_mm"), Some(json!(5.0)));
    assert_eq!(
        setup.remove("stock"),
        Some(json!({"side_mm": 0.0, "origin": "center"}))
    );
    let Opened::Mill(_, restored) = decode(&serde_json::to_vec(&file).unwrap()).unwrap() else {
        panic!("expected a milling draft")
    };
    assert_eq!(restored.setup.clearance_mm, 5.);
    assert_eq!(restored.setup.stock, StockSpec::default());
    assert_eq!(restored.path, job.path);
    assert_eq!(restored.motion, job.motion);
    file["process"]["mill"]["setup"]["safe_z"] = json!(100.);
    assert!(decode(&serde_json::to_vec(&file).unwrap()).is_err());
}

#[test]
fn stock_rejects_unknown_fields_and_invalid_side_allowances() {
    let job = demo();
    let data = mill("Плита", &job.part, job.setup).unwrap();
    let mut file: Value = serde_json::from_slice(&data).unwrap();
    file["process"]["mill"]["setup"]["stock"]["height_mm"] = json!(50.);
    assert!(decode(&serde_json::to_vec(&file).unwrap()).is_err());
    for side_mm in [-1.0, 100.01] {
        file["process"]["mill"]["setup"]["stock"] = json!({"side_mm": side_mm, "origin": "center"});
        assert!(decode(&serde_json::to_vec(&file).unwrap()).is_err());
        let mut setup = job.setup;
        setup.stock.side_mm = side_mm;
        assert!(mill("Плита", &job.part, setup).is_err());
    }
}

#[test]
fn opening_a_built_draft_rechecks_the_jaws_instead_of_trusting_the_build_flag() {
    let mut job = demo();
    let mut fixture = job.setup.accessories;
    fixture.plate = true;
    fixture.jaws = true;
    job.apply(Command::Accessories(fixture)).unwrap();
    job.apply(Command::Build).unwrap();
    let data = mill("Оснастка", &job.part, job.setup).unwrap();
    let Opened::Mill(_, restored) = decode(&data).unwrap() else {
        panic!("expected a milling draft")
    };
    assert_eq!(restored.motion.unwrap().fixture_count, 3);
    assert_eq!(
        restored.overlay.as_ref().unwrap().cuts,
        job.overlay.as_ref().unwrap().cuts
    );

    let mut file: Value = serde_json::from_slice(&data).unwrap();
    file["process"]["mill"]["setup"]["accessories"]["jaw_height"] = json!(150.);
    let Err(reason) = decode(&serde_json::to_vec(&file).unwrap()) else {
        panic!("loaded a build in contact with the jaws")
    };
    assert!(reason.contains("губк"), "{reason}");
}

#[test]
fn axes_and_fixture_survive_without_inventing_a_selection_or_passes() {
    for axes in Axes::ALL {
        let mut job = demo();
        job.apply(Command::Axes(axes)).unwrap();
        job.apply(Command::Select(None)).unwrap();
        let mut fixture = job.setup.accessories;
        fixture.plate = true;
        fixture.jaws = true;
        fixture.margin = 24.;
        job.apply(Command::Accessories(fixture)).unwrap();
        let data = mill("Оснастка", &job.part, job.setup).unwrap();
        let Opened::Mill(_, restored) = decode(&data).unwrap() else {
            panic!("expected a milling draft")
        };
        assert_eq!(restored.setup, job.setup);
        assert!(restored.setup.face.is_none());
        assert!(!restored.overlay.as_ref().unwrap().fixture.is_empty());
        assert_eq!(restored.segments, 0);
        assert!(restored.motion.is_none());
    }
}

#[test]
fn turning_restores_only_the_recipe_and_rechecks_limits() {
    let setup = turn::Setup {
        rpm: 950.,
        ..Default::default()
    };
    let data = turn("Вал", setup).unwrap();
    let Opened::Turn(name, mut job) = decode(&data).unwrap() else {
        panic!("expected a turning draft")
    };
    assert_eq!(name, "Вал");
    assert_eq!(job.setup, setup);
    assert!(job.undo().is_err());
    let mut file: Value = serde_json::from_slice(&data).unwrap();
    file["process"]["turn"]["setup"]["rpm"] = json!(0);
    assert!(decode(&serde_json::to_vec(&file).unwrap()).is_err());
    assert!(
        turn(
            "Вал",
            turn::Setup {
                profile: Profile::new(PostProcess::Mill(Axes::Three)),
                ..setup
            }
        )
        .is_err()
    );
}

#[test]
fn rejects_unknown_schema_mixed_processes_paths_and_changed_references() {
    let job = demo();
    let data = mill("Плита", &job.part, job.setup).unwrap();
    let file: Value = serde_json::from_slice(&data).unwrap();
    for (pointer, value) in [
        ("/version", json!(VERSION + 1)),
        ("/name", json!("../part.stl")),
        (
            "/process/mill/setup/face/face/id",
            json!(job.part.faces[0].id ^ 1),
        ),
        ("/process/mill/setup/face/face/body", json!(999)),
        ("/process/mill/setup/cut/tool/name", json!("unknown")),
        ("/process/mill/setup/cut/tool/diameter", json!(0.5)),
        ("/process/mill/setup/cut/holder/gauge", json!(0.5)),
        ("/process/mill/setup/cut/holder/name", json!("unknown")),
        ("/process/mill/setup/cut/material", json!("unknown")),
        ("/process/mill/setup/cut/ae", json!(-1)),
        ("/process/mill/setup/clearance_mm", json!(0.99)),
        ("/process/mill/setup/clearance_mm", json!(100.01)),
        ("/process/mill/setup/clearance_mm", Value::Null),
        (
            "/process/mill/setup/profile",
            json!(Profile::new(PostProcess::Turn)),
        ),
        ("/process/mill/setup/accessories/thickness", json!(-1)),
        ("/process/mill/bodies/0/triangles/0/0/0", json!(10_001)),
    ] {
        let mut changed = file.clone();
        *changed.pointer_mut(pointer).unwrap() = value;
        assert!(
            decode(&serde_json::to_vec(&changed).unwrap()).is_err(),
            "{pointer}"
        );
    }
    let mut changed = file.clone();
    changed["process"]["turn"] = json!({"setup": turn::Setup::default()});
    assert!(decode(&serde_json::to_vec(&changed).unwrap()).is_err());
    let mut changed = file.clone();
    changed["process"]["mill"]["bodies"][0]["path"] = json!("other.stl");
    assert!(decode(&serde_json::to_vec(&changed).unwrap()).is_err());
    let mut changed = file;
    changed["source"] = json!({"input":"other.stl"});
    assert!(decode(&serde_json::to_vec(&changed).unwrap()).is_err());
}

#[test]
fn refuses_forged_build_or_oversized_geometry() {
    let mut job = demo();
    job.apply(Command::Axes(Axes::Five)).unwrap();
    let mut file: Value =
        serde_json::from_slice(&mill("Плита", &job.part, job.setup).unwrap()).unwrap();
    file["process"]["mill"]["setup"]["build"] = json!(true);
    assert!(decode(&serde_json::to_vec(&file).unwrap()).is_err());
    let body = Body {
        triangles: vec![[[0.; 3]; 3]; 20_001],
    };
    assert!(model("Модель".into(), vec![body]).is_err());
    assert!(decode(&vec![b' '; MAX_BYTES + 1]).is_err());
}

#[test]
fn imported_bodies_survive_source_deletion_and_copy_never_overwrites() {
    let dir = std::env::temp_dir().join(format!(
        "camcraft-project-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let source = dir.join("source.camproj");
    let target = dir.join("copy.ccjob");
    let facets = demo().part.mesh_bodies().unwrap().remove(0);
    let entity = json!({
        "facets": facets, "translation":[32, 10, -3], "rotation":[0, 0, 0, 1]
    });
    let original = json!({"version":59, "entities":[entity, entity]});
    fs::write(&source, serde_json::to_vec(&original).unwrap()).unwrap();
    let imported = crate::data::load(&Source {
        input: Some(source.clone()),
        ..Default::default()
    })
    .unwrap();
    fs::remove_file(&source).unwrap();
    let part = surfaces::recognize(&imported.meshes).unwrap();
    let index = part
        .faces
        .iter()
        .position(|face| face.body == 1 && face.eligible)
        .unwrap();
    assert_eq!(part.faces[0].id, part.faces[index].id);
    let mut job = mill::Job::new(Arc::new(part));
    job.apply(Command::Select(Some(index))).unwrap();
    let data = mill("Два тела", &job.part, job.setup).unwrap();
    assert!(save(&source, &data).is_err());
    assert!(save(&target, b"{}").is_err() && !target.exists());
    save(&target, &data).unwrap();
    let other = turn("Вал", turn::Setup::default()).unwrap();
    assert!(save(&target, &other).is_err());
    assert_eq!(fs::read(&target).unwrap(), data);
    let Opened::Mill(model, restored) = open(&target).unwrap() else {
        panic!("expected a milling draft")
    };
    assert_eq!(restored.setup.face, Some(index));
    assert_eq!(model.center, imported.center);
    assert_eq!(model.radius, imported.radius);
    assert_eq!(model.meshes.len(), 2);
    for (a, b) in model.meshes.iter().zip(&imported.meshes) {
        assert_eq!(a.vertices, b.vertices);
    }
    fs::remove_file(target).unwrap();
    fs::remove_dir(dir).unwrap();
}

mod chain;
mod comparison;
