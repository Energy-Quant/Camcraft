//! Checks of the catalog, cutting relations and assembly registration for desktop tooling.
use super::*;

#[test]
fn default_and_formula() {
    let cut = Cut::default();
    let tool = &tools()[cut.tool];
    assert!(tool.flat && (6.0..=10.0).contains(&tool.diameter));
    assert!(fits(cut.tool, cut.holder));
    let r = rates(cut).unwrap();
    let rpm = cut.vc * 1000.0 / (std::f64::consts::PI * tool.diameter);
    assert!((r.rpm - rpm).abs() < 1e-9);
    assert!((r.feed - cut.fz * f64::from(cut.teeth) * rpm).abs() < 1e-9);
    assert!((r.plunge - r.feed * cut.plunge_pct / 100.0).abs() < 1e-9);
    assert_eq!(r.total_length, cut.stickout + holders()[cut.holder].gauge);
}

#[test]
fn catalog_and_compatibility() {
    assert_eq!(materials().len(), WorkMaterial::ALL.len());
    let cut = Cut::default();
    for token in ["ER", "Hydraulic", "Shrink"] {
        assert!(holders().iter().any(|h| h.name.contains(token)), "{token}");
    }
    assert!(holders().iter().all(|h| h.name.starts_with("HSK-A63")));
    let wrong = (0..holders().len()).find(|&i| !fits(cut.tool, i)).unwrap();
    assert!(
        rates(Cut {
            holder: wrong,
            ..cut
        })
        .is_err()
    );
    assert!(!fits(usize::MAX, cut.holder));
    assert!(!fits(cut.tool, usize::MAX));
    for label in [
        "Плоская фреза",
        "Сферическая фреза",
        "Радиусная фреза",
        "Спиральное сверло",
    ] {
        let index = tools().iter().position(|row| row.kind == label).unwrap();
        for material in 0..materials().len() {
            assert!(preset(index, material).is_ok(), "{label}, {material}");
        }
    }
}

#[test]
fn invalid_limits() {
    let cut = Cut::default();
    for invalid in [
        Cut {
            material: usize::MAX,
            ..cut
        },
        Cut {
            coolant: coolants().len(),
            ..cut
        },
        Cut {
            vc: f64::NAN,
            ..cut
        },
        Cut { vc: 1e6, ..cut },
        Cut { fz: 0.0, ..cut },
        Cut {
            fz: tools()[cut.tool].diameter,
            ..cut
        },
        Cut { teeth: 33, ..cut },
        Cut {
            ap: tools()[cut.tool].flute + 1.0,
            ..cut
        },
        Cut {
            ae: f64::INFINITY,
            ..cut
        },
        Cut { ae: 0.0, ..cut },
        Cut {
            plunge_pct: 100.1,
            ..cut
        },
        Cut {
            stickout: 0.0,
            ..cut
        },
        Cut {
            stickout: 250.0,
            ..cut
        },
    ] {
        assert!(rates(invalid).is_err(), "{invalid:?}");
        assert!(assembly(invalid).is_err(), "{invalid:?}");
    }
}

#[test]
fn meshes_register_tip_nose_and_gauge() {
    for kind in [
        "Плоская фреза",
        "Сферическая фреза",
        "Радиусная фреза",
        "Спиральное сверло",
    ] {
        let tool = tools().iter().position(|row| row.kind == kind).unwrap();
        let cut = preset(tool, 0).unwrap();
        let meshes = assembly(cut).unwrap();
        assert!(meshes.len() >= 4);
        assert!(meshes.iter().all(|m| m.node == crate::types::Node::Model
            && !m.vertices.is_empty()
            && m.vertices.len() % 3 == 0));
        let points: Vec<_> = meshes.iter().flat_map(|m| &m.vertices).collect();
        assert!(points.iter().flat_map(|p| p.iter()).all(|x| x.is_finite()));
        let z = |start, bound: fn(f32, f32) -> f32| points.iter().map(|p| p[2]).fold(start, bound);
        assert_eq!(z(f32::INFINITY, f32::min), 0.0);
        assert_eq!(
            z(f32::NEG_INFINITY, f32::max),
            rates(cut).unwrap().total_length as f32
        );
        assert!(points.iter().any(|p| p[2] == cut.stickout as f32));
    }
}

#[test]
fn eight_mm_flat_carbide_in_6061() {
    let c = Cut::default();
    let rates = rates(c).unwrap();
    assert!((rates.rpm - 9947.184).abs() < 0.001);
    assert!((rates.feed - 1492.078).abs() < 0.001);
    let load = rates.load.unwrap();
    assert!((load.cm3_min - 3.342254).abs() < 1e-5);
    assert!((load.drive_kw - 0.128449).abs() < 1e-5);
    assert!((load.torque_nm - 0.098649).abs() < 1e-5);
}
