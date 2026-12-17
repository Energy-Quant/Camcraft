//! #4714: the 2D Pocket on the kernel with Offset rings plans common pocket
//! shapes as one spiral, with no break, at the usual stepovers (a load of
//! 0.1 to 0.5 of the tool diameter): the operation is complete, and the
//! load stage names no fallback. The dog bone, whose cutter-centre area is
//! two pieces at this tool, is cut ring by ring with a named fallback, and
//! is complete too. Before #4714 (read on the side branch at 58e0b9665)
//! the T broke at 0.1 to 0.5, the kite at 0.2 to 0.4 and the rectangle at
//! 0.1, 0.35 and 0.5. The shape of the cuts (one spiral, the wall ring
//! last) is pinned in `camcraft-pathkernel` (`load_spiral`).

use super::fixture::{dog_bone, disc, pocket_params, rect, region};
use super::k6_pocket::closed;
use camcraft_motion::geo2d::{Point2, Region};
use camcraft_motion::machining2d::{PassStart, PocketStrategy, pocket_on_kernel};
use camcraft_motion::pathkernel::load::{SPIRAL_BREAK, SPIRAL_FALLBACK};

fn p(x: f64, y: f64) -> Point2 {
    Point2::new(x, y)
}

/// A T (bar 60 x 20, stem 20 x 30), as `k3_spiral_break` before #4714.
pub(super) fn t_pocket() -> Region {
    region(vec![vec![p(0.0, 0.0), p(60.0, 0.0), p(60.0, 20.0), p(40.0, 20.0), p(40.0, 50.0), p(20.0, 50.0), p(20.0, 20.0), p(0.0, 20.0)]])
}

fn kite() -> Region {
    region(vec![vec![p(0.0, 0.0), p(20.0, -10.0), p(60.0, 0.0), p(20.0, 10.0)]])
}

/// The common shapes of the sweep, each one centre area.
fn shapes() -> Vec<(&'static str, Region)> {
    let star = (0..10)
        .map(|i| {
            let a = std::f64::consts::PI * f64::from(i) / 5.0;
            let r = if i % 2 == 0 { 30.0 } else { 13.0 };
            p(r * a.cos(), r * a.sin())
        })
        .collect();
    vec![
        ("T", t_pocket()),
        ("kite", kite()),
        ("rectangle 60 x 30", region(vec![rect(0.0, 0.0, 60.0, 30.0)])),
        ("disc", disc()),
        ("square", region(vec![rect(-20.0, -20.0, 20.0, 20.0)])),
        ("L", region(vec![vec![p(0.0, 0.0), p(50.0, 0.0), p(50.0, 20.0), p(20.0, 20.0), p(20.0, 50.0), p(0.0, 50.0)]])),
        ("triangle", region(vec![vec![p(0.0, 0.0), p(60.0, 0.0), p(30.0, 40.0)]])),
        ("U", region(vec![vec![p(0.0, 0.0), p(60.0, 0.0), p(60.0, 40.0), p(42.0, 40.0), p(42.0, 15.0), p(18.0, 15.0), p(18.0, 40.0), p(0.0, 40.0)]])),
        ("plus", region(vec![vec![p(20.0, 0.0), p(40.0, 0.0), p(40.0, 20.0), p(60.0, 20.0), p(60.0, 40.0), p(40.0, 40.0), p(40.0, 60.0), p(20.0, 60.0), p(20.0, 40.0), p(0.0, 40.0), p(0.0, 20.0), p(20.0, 20.0)]])),
        ("star", region(vec![star])),
        ("zigzag", region(vec![vec![p(0.0, 0.0), p(20.0, 20.0), p(40.0, 0.0), p(60.0, 20.0), p(60.0, 40.0), p(40.0, 20.0), p(20.0, 40.0), p(0.0, 20.0)]])),
        ("trapezoid", region(vec![vec![p(0.0, 0.0), p(70.0, 0.0), p(50.0, 25.0), p(15.0, 25.0)]])),
    ]
}

const LOADS: [f64; 9] = [0.1, 0.15, 0.2, 0.25, 0.3, 0.35, 0.4, 0.45, 0.5];

/// The notes of the pocket `part` with Offset rings at `load`; a panic
/// names the shape and the load when the level is not planned complete.
fn planned(name: &str, part: &Region, load: f64) -> Vec<String> {
    let mut prm = pocket_params(PocketStrategy::OffsetRings);
    prm.optimal_load = load;
    match pocket_on_kernel(part, &prm, &[], &closed(PassStart::Inside)) {
        Ok(path) => {
            assert!(!path.moves.is_empty(), "{name} at {load}: moves");
            path.notes
        }
        Err(e) => panic!("{name} at load {load}: the operation is complete: {e}"),
    }
}

fn assert_spiral(name: &str, part: &Region, load: f64) {
    let notes = planned(name, part, load);
    assert!(!notes.iter().any(|n| n.contains(SPIRAL_BREAK)), "{name} at {load}: no break: {notes:?}");
    assert!(!notes.iter().any(|n| n.contains(SPIRAL_FALLBACK)), "{name} at {load}: the spiral is made: {notes:?}");
}

/// The three cases of #4713 that broke: complete, one spiral, no break.
#[test]
fn k3_the_t_the_kite_and_the_rectangle_plan_a_spiral_without_a_break() {
    assert_spiral("T", &t_pocket(), 0.25);
    assert_spiral("kite", &kite(), 0.2);
    assert_spiral("rectangle 60 x 30", &region(vec![rect(0.0, 0.0, 60.0, 30.0)]), 0.35);
}

#[test]
#[ignore = "heavy lane: twelve pocket shapes at nine loads on the kernel - about 75 s in release"]
fn k3_common_pockets_plan_a_spiral_at_each_load() {
    for (name, part) in shapes() {
        for load in LOADS {
            assert_spiral(name, &part, load);
        }
    }
    // The dog bone: two centre pieces, the rings one by one, complete.
    for load in LOADS {
        let notes = planned("dog bone", &dog_bone(), load);
        assert!(notes.iter().any(|n| n.contains(SPIRAL_FALLBACK)), "dog bone at {load}: the fallback is named: {notes:?}");
        assert!(!notes.iter().any(|n| n.contains(SPIRAL_BREAK)), "dog bone at {load}: no break: {notes:?}");
    }
}

/// #5003: the last spiral revolution and the wall ring meet at the wall
/// seam. A fitted arc of the wall ring over that stretch crossed the
/// chords of the revolution (T at 0.25, E at 0.30), and the Crossing
/// warning held the post. No feed of the spiral or the wall ring crosses
/// another at these loads.
///
/// Sync 4 of `side/path-kernel` (#4881): main's exact helix (a1, #7437)
/// cuts a flat circle of the helix radius on the floor after the helix,
/// and the spiral cut after it runs through that circle. The crossings are
/// pinned by count, and each has one move of the flat circle
/// (`k6_pocket::flat_circle_moves`); the seam pin holds on the moves that
/// are not the flat circle. #7494 (the a2 seed pick) reads them again.
const FLAT_CIRCLE_CROSSINGS: [(&str, f64, usize); 4] = [("T", 0.01, 4), ("T", 0.001, 4), ("E", 0.01, 2), ("E", 0.001, 2)];

#[test]
fn k3_the_wall_ring_does_not_cross_the_last_revolution_at_its_seam() {
    for (name, part, load) in [("T", t_pocket(), 0.25), ("E", super::k3_spiral_break::e_pocket(), 0.30)] {
        let mut prm = pocket_params(PocketStrategy::OffsetRings);
        prm.optimal_load = load;
        let path = pocket_on_kernel(&part, &prm, &[], &closed(PassStart::Inside)).unwrap_or_else(|e| panic!("{name} at {load}: {e}"));
        let flat = super::k6_pocket::flat_circle_moves(&path);
        for tol in [0.01, 0.001] {
            let pairs = camcraft_motion::verify::crossed_pairs_all(&path, tol);
            eprintln!("{name} at {load}, chord tol {tol}: {pairs:?}, flat circle moves {flat:?}");
            let off: Vec<&[usize; 2]> = pairs.iter().filter(|p| !p.iter().any(|i| flat.contains(i))).collect();
            assert!(off.is_empty(), "{name} at {load}, chord tol {tol}: no feed crossing but on a1's flat circle: {off:?}");
            let pinned = FLAT_CIRCLE_CROSSINGS.iter().find(|(n, t, _)| *n == name && *t == tol).map(|(_, _, c)| *c);
            assert_eq!(Some(pairs.len()), pinned, "{name} at {load}, chord tol {tol}: the crossings with a1's flat circle");
        }
    }
}
