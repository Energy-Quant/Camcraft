//! #7122: two straight descents (ramp legs) whose Z bands overlap but
//! that pass their one XY meeting point at different depths do not cross
//! at a shared depth, exactly as two planar feeds on different planes do
//! not. A rest pass that ramps in air over a track an earlier entry cut
//! deeper was held for it. Descents that meet at one depth still cross,
//! and arcs (one chord or several) and near-parallel pairs keep the
//! whole-band reading.
//!
//! Gate map (#7122): covers camcraft_sim::verify (crossing).
//!
//! Provenance: the orientation predicate (O'Rourke, "Computational
//! Geometry in C") the law already cites, and the line-line meeting
//! point of the same text; our own fixtures.

use camcraft_sim::cl::{Move, MoveKind, Toolpath};
use camcraft_sim::geo2d::Point2;
use camcraft_sim::geometry::Point3;
use camcraft_sim::verify::{DESCENT_DEPTH_TOL, crossed_pairs, crossed_pairs_all, verify_crossed_pairs, verify_crossed_pairs_all};

fn feed(a: Point3, b: Point3) -> Move {
    Move::new(MoveKind::Feed, a, b, Some(400.0))
}

/// The pairs, the same for the generators' exact law and the verifier's
/// (no joint here for the #7035 rule to read), bucketed and all-pairs.
fn pairs(moves: Vec<Move>) -> Vec<[usize; 2]> {
    let t = Toolpath { moves, ..Toolpath::default() };
    let all = crossed_pairs_all(&t, 0.01);
    assert_eq!(crossed_pairs(&t, 0.01), all, "the bucketed law and the reference agree");
    assert_eq!(verify_crossed_pairs(&t, 0.01), all, "the verifier reads the pair the same");
    assert_eq!(verify_crossed_pairs_all(&t, 0.01), all, "the verifier's reference too");
    all
}

/// A ramp leg along Y at x 0 from Z 9.87 to 9.52, and a short leg across
/// it at y 0 descending from `z0` by 0.002 - the shape of the #7122 pair.
fn ramp_and_cross(z0: f64) -> Vec<Move> {
    vec![
        feed(Point3::new(-1.0, 0.0, z0), Point3::new(1.0, 0.0, z0 - 0.002)),
        feed(Point3::new(0.0, 3.0, 9.87), Point3::new(0.0, -3.0, 9.52)),
    ]
}

#[test]
fn descents_that_meet_at_different_depths_do_not_cross() {
    // The long leg passes y 0 at Z 9.695; the short leg is 0.15 below.
    // Their bands overlap (9.543..9.545 lies in 9.52..9.87): before
    // #7122 this read as a crossing.
    assert_eq!(pairs(ramp_and_cross(9.545)), Vec::<[usize; 2]>::new());
    // The same leg 0.15 above the ramp's depth at the meeting point.
    assert_eq!(pairs(ramp_and_cross(9.846)), Vec::<[usize; 2]>::new());
}

#[test]
fn descents_that_meet_at_one_depth_still_cross() {
    // The short leg passes x 0 at 9.696, 1 um above the ramp's 9.695.
    assert_eq!(pairs(ramp_and_cross(9.697)), vec![[0, 1]]);
    // Just inside the tolerance still crosses; just outside does not
    // (the short leg passes x 0 at 9.695 + dz).
    let at = |dz: f64| ramp_and_cross(9.696 + dz);
    assert_eq!(pairs(at(0.9 * DESCENT_DEPTH_TOL)), vec![[0, 1]]);
    assert_eq!(pairs(at(-0.9 * DESCENT_DEPTH_TOL)), vec![[0, 1]]);
    assert_eq!(pairs(at(1.1 * DESCENT_DEPTH_TOL)), Vec::<[usize; 2]>::new());
    assert_eq!(pairs(at(-1.1 * DESCENT_DEPTH_TOL)), Vec::<[usize; 2]>::new());
}

#[test]
fn near_parallel_descents_keep_the_band_reading() {
    // 0.0005 rad apart: the meeting point is not read; overlapping bands
    // cross, as before #7122, even with the depths far apart there.
    let s = 0.0005f64;
    let moves = vec![
        feed(Point3::new(0.0, -10.0, 9.9), Point3::new(0.0, 10.0, 9.5)),
        // Passes y 0 at 9.56, the first leg there at 9.7.
        feed(Point3::new(-10.0 * s, -10.0, 9.52), Point3::new(10.0 * s, 10.0, 9.6)),
    ];
    assert_eq!(pairs(moves), vec![[0, 1]]);
}

#[test]
fn a_descending_arc_keeps_the_band_reading() {
    // A helix half turn of radius 2 about the origin from Z 9.9 to 9.5,
    // across a straight leg descending 9.61 to 9.6 near the arc's top
    // (where the arc is near 9.68): the arc's chords carry the move's Z
    // ends, so the band decides, as before #7122.
    let o = Point2::new(0.0, 0.0);
    let moves = vec![
        feed(Point3::new(2.0, 0.0, 9.9), Point3::new(-2.0, 0.0, 9.5)).with_arc(o, true),
        feed(Point3::new(0.3, 0.0, 9.61), Point3::new(0.3, 5.0, 9.6)),
    ];
    assert_eq!(pairs(moves), vec![[0, 1]]);
}

#[test]
fn a_one_chord_descending_arc_keeps_the_band_reading() {
    // A clockwise arc of radius 100 about (0, -100) over its top, from
    // x -1 to x 1 (sagitta 0.005, under the 0.01 chord tolerance), so its
    // one chord runs from end to end - yet the move is no straight line,
    // and its Z need not follow the chord. It descends 9.9 to 9.5; a
    // straight leg across it descends 9.61 to 9.6. At the meeting point
    // the chord reads 9.7, 0.09 above the leg, but the arc keeps the
    // band rule: the bands overlap, so the pair crosses, as before #7122.
    let y = 9999f64.sqrt() - 100.0;
    let arc = feed(Point3::new(-1.0, y, 9.9), Point3::new(1.0, y, 9.5)).with_arc(Point2::new(0.0, -100.0), false);
    assert_eq!(arc.chords(0.01).len(), 1, "the arc fits in one chord");
    let moves = vec![arc, feed(Point3::new(0.0, 3.0, 9.61), Point3::new(0.0, -3.0, 9.6))];
    assert_eq!(pairs(moves), vec![[0, 1]]);
}
