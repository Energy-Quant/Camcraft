//! +Z comparison regressions against CamCraft's demo plate and through-window.
use super::*;
use crate::surfaces::{demo, recognize};
use crate::types::{Mesh, Node};
use camcraft_geometry::geometry::Aabb;

fn plate() -> Mesh {
    demo().meshes.remove(0)
}

fn blank() -> Blank {
    Blank {
        bounds: Aabb {
            min: Point3::new(-50., -35., 0.),
            max: Point3::new(50., 35., 13.),
        },
        origin: Point3::new(0., 0., 13.),
    }
}

fn grid(cell: f64) -> Dexel {
    Dexel::block(0., 0., 100., 70., 0., cell).unwrap()
}

#[test]
fn machine_before_model_keeps_dense_ids_and_original_window() {
    let mut base = plate();
    base.node = Node::Base;
    let part = recognize(&[base, plate()]).unwrap();
    assert!(part.faces.iter().all(|face| face.body == 0));
    assert_eq!(part.mesh_bodies().unwrap().len(), 1);
    let map = compare(&part, blank(), &grid(1.), 0.01).unwrap();
    assert_eq!(map.bands.len(), 7000);
    assert_eq!(map.bands[0], Band::Extra);
    assert_eq!(map.bands[50 + 35 * 100], Band::Outside);
    assert_eq!(map.stats.extra_mm3, 7000. - 32. * 20.);
    assert_eq!(map.stats.outside_mm3, 32. * 20. * 13.);
    assert_eq!(map.stats.max_extra_mm, 1.);
    assert_eq!(map.stats.below_mm3, 0.);
    assert_eq!(map.stats.unknown_mm2, 0.);
}

#[test]
fn tolerance_changes_bands_not_volumes_or_depths() {
    let part = recognize(&[plate()]).unwrap();
    let mut dex = grid(0.5);
    let p = Point3::new(1.25, 0.75, -2.);
    dex.cut_chord(p, p, 0.125);
    let map = compare(&part, blank(), &dex, 0.99).unwrap();
    assert_eq!(map.bands[2 + dex.nx], Band::Below);
    assert_eq!(map.stats.below_mm3, 0.25);
    assert_eq!(map.stats.max_below_mm, 1.);
    assert_eq!(map.stats.extra_mm3, 7000. - 640. - 0.25);
    let relaxed = compare(&part, blank(), &dex, 1.).unwrap();
    assert_eq!(relaxed.bands[2 + dex.nx], Band::Near);
    assert_eq!(relaxed.bands[0], Band::Near);
    assert_eq!(relaxed.stats, map.stats);
}

#[test]
fn partial_cells_only_count_their_actual_footprint() {
    let part = recognize(&[plate()]).unwrap();
    let mut block = blank();
    block.bounds.max.x += 0.25;
    block.bounds.max.y += 0.75;
    let dex = Dexel::block(0., 0., 100.25, 70.75, 0., 1.).unwrap();
    let map = compare(&part, block, &dex, 0.01).unwrap();
    assert_eq!(map.bands[100], Band::Unknown);
    assert_eq!(map.bands[70 * dex.nx], Band::Outside);
    assert_eq!(map.stats.unknown_mm2, 0.25 * 70.75);
    assert_eq!(map.stats.outside_mm3, (640. + 100. * 0.75) * 13.);
    assert_eq!(map.stats.extra_mm3, 6360.);
}

#[test]
fn upper_surface_combines_bodies_regardless_of_winding() {
    let mut lower = plate();
    for v in &mut lower.vertices {
        v[2] *= 0.5;
    }
    let mut reversed = plate();
    for tri in reversed.vertices.chunks_exact_mut(3) {
        tri.swap(1, 2);
    }
    let part = recognize(&[reversed, lower]).unwrap();
    let map = compare(&part, blank(), &grid(1.), 0.01).unwrap();
    assert_eq!(map.stats.extra_mm3, 6360.);
    assert_eq!(map.stats.outside_mm3, 640. * 13.);
}

#[test]
fn reversed_facet_or_missing_face_blocks_only_comparison() {
    let mut flipped = plate();
    flipped.vertices.swap(1, 2);
    let mut open = plate();
    open.vertices.truncate(93);
    for bad in [flipped, open] {
        let part = recognize(&[plate(), bad, plate()]).unwrap();
        assert_eq!(part.open_body, Some(1));
        assert_eq!(part.mesh_bodies().unwrap().len(), 3);
        assert!(compare(&part, blank(), &grid(1.), 0.01).is_err_and(|e| e.contains("Тело 2")));
        let mut job = crate::mill::Job::new(std::sync::Arc::new(part));
        assert!(
            job.apply(crate::mill::Command::Build)
                .is_err_and(|e| e.contains("Тело 2"))
        );
        assert!(job.path.is_none());
    }
}

#[test]
fn missed_body_is_not_treated_as_air() {
    let mut tiny = plate();
    for v in &mut tiny.vertices {
        v[0] *= 0.005;
        v[1] *= 0.005;
    }
    let part = recognize(&[plate(), tiny]).unwrap();
    assert_eq!(part.open_body, None);
    assert!(compare(&part, blank(), &grid(1.), 0.01).is_err_and(|e| e.contains("тела 2")));
}

#[test]
fn raster_budget_accounts_for_all_bodies_before_projection() {
    let meshes: Vec<_> = (0..128).map(|_| plate()).collect();
    let part = recognize(&meshes).unwrap();
    assert!(compare(&part, blank(), &grid(0.3125), 0.01).is_err_and(|e| e.contains("40000000")));
}

#[test]
fn refuses_invalid_tolerance_grid_and_out_of_stock_heights() {
    let part = recognize(&[plate()]).unwrap();
    let mut dex = grid(1.);
    for tol in [0., -1., f64::INFINITY, f64::NAN] {
        assert!(compare(&part, blank(), &dex, tol).is_err());
    }
    dex.x0 = 1.;
    assert!(compare(&part, blank(), &dex, 0.1).is_err());
    dex.x0 = 0.;
    let p = Point3::new(0.5, 0.5, -13.0000001);
    dex.cut_chord(p, p, 0.25);
    assert_eq!(
        compare(&part, blank(), &dex, 0.1)
            .unwrap()
            .stats
            .max_below_mm,
        12.
    );
    let p = Point3::new(0.5, 0.5, -14.);
    dex.cut_chord(p, p, 0.25);
    assert!(compare(&part, blank(), &dex, 0.1).is_err());
}
