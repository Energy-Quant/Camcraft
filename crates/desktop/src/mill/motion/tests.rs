//! Linked-motion checks using CamCraft's demo plate and synthetic fixture boxes.
use super::*;
use crate::mill::{Job, accessories};
use crate::surfaces::{demo, recognize};
use std::sync::Arc;

fn fixture(min: [f32; 3], max: [f32; 3]) -> FixtureBox {
    FixtureBox {
        min: point(min),
        max: point(max),
    }
}

fn traverse() -> Move {
    Move::new(
        MoveKind::Rapid,
        Point3::new(-10., 0., 4.),
        Point3::new(10., 0., 4.),
        None,
    )
}

#[test]
fn obstacle_between_clear_endpoints_refuses_the_whole_segment() {
    let band = Band::new("фреза", 0., 2., 1.).unwrap();
    let obstacle = fixture([-0.1, -0.1, 4.5], [0.1, 0.1, 5.]);
    let movement = traverse();
    for p in [movement.from, movement.to] {
        assert!(!band.hits(&Move::new(MoveKind::Rapid, p, p, None), &obstacle));
    }
    let error = check_move(3, &movement, &[band], &[("губка", obstacle)]).unwrap_err();
    assert!(error.contains("Отрезок 3, переход: фреза — губка"));
}

#[test]
fn tangent_band_contacts_count_but_clearance_does_not() {
    let band = Band::new("фреза", 0., 2., 1.).unwrap();
    assert!(band.hits(&traverse(), &fixture([-1., 1., 3.], [1., 2., 4.])));
    assert!(!band.hits(&traverse(), &fixture([-1., 1., 3.], [1., 2., 3.99])));
    assert!(!band.hits(&traverse(), &fixture([-1., 1.01, 3.], [1., 2., 4.])));
    let vertical = Move::new(
        MoveKind::Plunge,
        Point3::new(0., 0., 4.),
        Point3::new(0., 0., 2.),
        Some(1.),
    );
    assert!(!band.hits(&vertical, &fixture([0.8, 0.8, 3.], [1., 1., 4.])));
    assert!(band.hits(&vertical, &fixture([0.7, 0.7, 3.], [1., 1., 4.])));
}

#[test]
fn tall_obstacle_can_hit_only_the_holder() {
    let cutter = Band::new("фреза", 0., 5., 1.).unwrap();
    let shank = Band::new("хвостовик", 5., 10., 1.).unwrap();
    let holder = Band::new("держатель", 10., 30., 4.).unwrap();
    let obstacle = fixture([-1., 2., 15.], [1., 3., 16.]);
    let error = check_move(
        1,
        &traverse(),
        &[cutter, shank, holder],
        &[("губка", obstacle)],
    )
    .unwrap_err();
    assert!(error.contains("держатель — губка"));
}

fn plate() -> (Passes, Setup, Rates, Aabb, Overlay) {
    let part = Arc::new(recognize(&demo().meshes).unwrap());
    let bounds = accessories::bounds(&part).unwrap();
    let setup = Job::new(Arc::clone(&part)).setup;
    let rates = tooling::rates(setup.cut).unwrap();
    let index = setup.face.unwrap();
    let tool = &tooling::tools()[setup.cut.tool];
    let passes = part.passes(index, tool.diameter, setup.cut.ae).unwrap();
    let overlay = Overlay {
        fill: part.highlight(index),
        cuts: passes.segments.iter().flatten().copied().collect(),
        ..Overlay::default()
    };
    (passes, setup, rates, bounds, overlay)
}

#[test]
fn invalid_infeed_leaves_the_overlay_untouched() {
    let (passes, mut setup, rates, bounds, mut overlay) = plate();
    setup.cut.ap = f64::NAN;
    assert!(plan(&passes, setup, &rates, bounds, &mut overlay).is_err());
    assert!(overlay.links.is_empty() && overlay.approaches.is_empty());
    assert!(!overlay.checked_fixture);
}

#[test]
fn demo_links_are_chained_and_cross_the_window_only_at_clearance() {
    let (passes, mut setup, rates, bounds, mut overlay) = plate();
    setup.accessories.plate = true;
    overlay.fixture = setup
        .accessories
        .wires(setup.fixture_bounds(bounds).unwrap())
        .unwrap();
    let (stats, path) = plan(&passes, setup, &rates, bounds, &mut overlay).unwrap();
    assert!(overlay.checked_fixture);
    assert_eq!(stats.fixture_count, 1);
    assert!(stats.safe_z >= bounds.max.z + setup.cut.ap + setup.clearance_mm);
    assert_eq!(stats.moves, path.len());
    assert!(path.is_chained());
    assert_eq!(path.start().unwrap().z, stats.safe_z);
    assert_eq!(path.end().unwrap().z, stats.safe_z);
    assert!(path.moves.iter().any(|m| {
        m.kind == MoveKind::Rapid
            && m.from.z == stats.safe_z
            && m.to.z == stats.safe_z
            && m.from.y == m.to.y
            && m.to.y.abs() < 10.
            && m.from.x < -16.
            && m.to.x > 16.
    }));
}

#[test]
fn changing_clearance_changes_links_and_infeed_but_not_working_feed() {
    let (passes, mut setup, rates, bounds, mut overlay) = plate();
    setup.clearance_mm = 5.;
    let (low, low_path) = plan(&passes, setup, &rates, bounds, &mut overlay).unwrap();
    setup.clearance_mm = 15.;
    let (high, high_path) = plan(&passes, setup, &rates, bounds, &mut overlay).unwrap();
    assert_eq!(high.moves, low.moves);
    assert!(high.link_mm > low.link_mm && high.plunge_mm > low.plunge_mm);
    assert!((high.plunge_s - 60. * high.plunge_mm / rates.plunge).abs() < 1e-9);
    assert_eq!(
        overlay.cuts,
        passes
            .segments
            .iter()
            .flatten()
            .copied()
            .collect::<Vec<_>>()
    );
    let working = |path: Toolpath| {
        path.moves
            .into_iter()
            .filter(|m| m.kind == MoveKind::Feed)
            .collect::<Vec<_>>()
    };
    assert_eq!(working(low_path), working(high_path));
}
