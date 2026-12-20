//! Nominal-map mesh regressions using the local CamCraft demo plate.
use super::super::Point3;
use super::*;
use crate::mill::{Command, Job};
use crate::surfaces::{demo, recognize};

fn plate() -> (Blank, Dexel) {
    let mut job = Job::new(Arc::new(recognize(&demo().meshes).unwrap()));
    job.apply(Command::Build).unwrap();
    let blank = job.blank().unwrap();
    let [x, y, _] = blank.size();
    let dex = Dexel::block(0., 0., x, y, 0., x / 7.5).unwrap();
    (blank, dex)
}

#[test]
fn rejects_short_and_long_band_maps() {
    let (blank, dex) = plate();
    let cells = dex.nx * dex.ny;
    for len in [cells - 1, cells + 1] {
        let bands = vec![Band::Unknown; len];
        assert!(build(blank, &dex, Some(&bands)).is_err());
    }
}

#[test]
fn flat_row_splits_by_band_without_changing_removed_volume() {
    let (blank, mut dex) = plate();
    let [x, y, _] = blank.size();
    let p = Point3::new(x / 2., y / 2., -0.5);
    dex.cut_chord(p, p, x.hypot(y) * 2.);
    let mut bands = vec![Band::Unknown; dex.nx * dex.ny];
    bands[..5].copy_from_slice(&[
        Band::Near,
        Band::Near,
        Band::Extra,
        Band::Outside,
        Band::Below,
    ]);

    let (plain, volume) = build(blank, &dex, None).unwrap();
    let (mapped, mapped_volume) = build(blank, &dex, Some(&bands)).unwrap();
    assert!((volume - x * y * 0.5).abs() < 1e-6);
    assert_eq!(mapped_volume, volume);
    assert_eq!(removed(blank, &dex).unwrap(), volume);

    let count = |overlay: &Overlay, color: [f32; 3]| {
        overlay
            .isolated
            .as_ref()
            .unwrap()
            .meshes
            .iter()
            .filter(|mesh| mesh.color == color)
            .map(|mesh| mesh.vertices.len())
            .sum::<usize>()
    };
    assert_eq!(count(&plain, COLORS[LOWERED]), 6 * dex.ny);
    for color in [
        [0.54, 0.68, 0.78],
        [1., 0.57, 0.11],
        [0.60, 0.38, 0.94],
        [1., 0.08, 0.08],
    ] {
        assert_eq!(count(&mapped, color), 6);
    }
    assert_eq!(count(&mapped, [0.26, 0.27, 0.3]), 6 * dex.ny);
}
