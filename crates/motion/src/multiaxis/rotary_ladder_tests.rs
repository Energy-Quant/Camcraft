//! Pins of the ladder law and the air test (#7470).

use std::cell::Cell;

use super::*;
use crate::multiaxis::rotary_flow_unwrap::basis;

fn ladder(stepdown: f64, max_passes: Option<u32>) -> Ladder {
    Ladder { stepdown, max_passes }
}

fn x_axis() -> Axis {
    Axis { origin: Point3::new(0.0, 0.0, 0.0), dir: Point3::new(1.0, 0.0, 0.0) }
}

#[test]
fn the_levels_step_in_from_one_stepdown_under_the_stock_to_the_allowance() {
    // 3.2 mm of stock, 1 mm steps, 0.2 left: 3 levels at 2.2, 1.2, 0.2.
    let a = allowances("K", 0.2, 3.2, &ladder(1.0, None)).expect("ladder");
    assert_eq!(a.len(), 3);
    for (got, want) in a.iter().zip([2.2, 1.2, 0.2]) {
        assert!((got - want).abs() < 1e-12, "{a:?}");
    }
    // The top level stands within one stepdown of the stock's skin.
    assert!(3.2 - a[0] <= 1.0 + 1e-12);
    // An exact multiple adds no air level; a shallow stock is one level.
    assert_eq!(allowances("K", 0.0, 3.0, &ladder(1.0, None)).expect("exact").len(), 3);
    assert_eq!(allowances("K", 0.5, 0.2, &ladder(1.0, None)).expect("shallow"), vec![0.5]);
}

#[test]
fn the_door_refuses_a_stepdown_that_is_not_a_positive_depth_and_a_zero_cap() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let e = check_ladder("Rotary Flow", &ladder(bad, None)).expect_err("refused");
        assert!(e.to_string().contains("stepdown must be a radial depth above 0"), "{e}");
    }
    let e = check_ladder("Rotary Flow", &ladder(1.0, Some(0))).expect_err("zero cap");
    assert!(e.to_string().contains("max passes must be 1 or more"), "{e}");
    assert!(check_ladder("Rotary Flow", &ladder(0.5, Some(1))).is_ok());
}

#[test]
fn a_cap_below_the_levels_needed_is_refused_never_squeezed() {
    let e = allowances("Rotary Flow", 0.0, 3.5, &ladder(1.0, Some(3))).expect_err("capped");
    assert!(e.to_string().contains("needs 4 levels, but max passes is 3"), "{e}");
    assert_eq!(allowances("Rotary Flow", 0.0, 3.5, &ladder(1.0, Some(4))).expect("fits").len(), 4);
    let e = allowances("Rotary Flow", 0.0, 1e6, &ladder(1.0, None)).expect_err("budget");
    assert!(e.to_string().contains("more than 200 levels"), "{e}");
}

/// A ball of r 3 about the X axis against a 10 mm stock cylinder.
fn air_at(stock_r: f64, c: &AxisControl, a: Point3, b: Point3) -> bool {
    let ax = x_axis();
    let bs = basis(&ax).expect("basis");
    let n = Cell::new(0);
    Air::new(&ax, &bs, AirSpec { stock_r, r: 3.0, floor: None, above: None, skipped: &n }, c).is_air(a, b)
}

#[test]
fn a_move_is_air_only_when_the_swept_ball_clears_the_stock_cylinder() {
    let c = AxisControl { lead_deg: 0.0, lag_deg: 0.0, max_tilt_deg: Some(60.0) };
    // An axial move at centre radius 13.1: the ball stands 0.1 clear.
    let (a, b) = (Point3::new(0.0, 13.1, 0.0), Point3::new(5.0, 13.1, 0.0));
    assert!(air_at(10.0, &c, a, b));
    // At 12.9 the ball dips into the stock: not air.
    assert!(!air_at(10.0, &c, Point3::new(0.0, 12.9, 0.0), Point3::new(5.0, 12.9, 0.0)));
}

#[test]
fn the_chord_dip_and_the_pose_drift_keep_a_move_in_the_stock() {
    let c = AxisControl { lead_deg: 0.0, lag_deg: 0.0, max_tilt_deg: Some(60.0) };
    // Across 30 deg of azimuth the ends stand 0.20 clear once the pose
    // drift (0.10) is taken, but the chord dips to 13.3 cos 15 = 12.85
    // at its middle: the ball cuts 0.25 into the stock there.
    let (s, co) = (30f64.to_radians().sin(), 30f64.to_radians().cos());
    let (a, b) = (Point3::new(0.0, 13.3, 0.0), Point3::new(0.0, 13.3 * co, 13.3 * s));
    assert!(!air_at(10.0, &c, a, b), "the chord dips into the stock");
    // A short turn (1 deg) at 13.05 is air with no lean...
    let t = 1f64.to_radians();
    let (a, b) = (Point3::new(0.0, 13.05, 0.0), Point3::new(0.0, 13.05 * t.cos(), 13.05 * t.sin()));
    assert!(air_at(10.0, &c, a, b));
    // ...but a 20 deg lead lets the pose swing 41 deg between the two
    // ends: the interpolated ball may sag 0.19 mm, more than the 0.05
    // the chord leaves.
    let lean = AxisControl { lead_deg: 20.0, ..c };
    assert!(!air_at(10.0, &lean, a, b));
}

#[test]
fn spans_are_the_runs_of_moves_that_meet_stock() {
    let ax = x_axis();
    let bs = basis(&ax).expect("basis");
    let n = Cell::new(0);
    let c = AxisControl::default();
    let air = Air::new(&ax, &bs, AirSpec { stock_r: 10.0, r: 3.0, floor: None, above: None, skipped: &n }, &c);
    // Stations along X, radius 12 (in stock) or 14 (air).
    let rad = [12.0, 12.0, 14.0, 14.0, 14.0, 12.0, 12.0];
    let pts: Vec<Point3> = rad.iter().enumerate().map(|(i, r)| Point3::new(i as f64, *r, 0.0)).collect();
    let spans = air.spans(&pts);
    // The move 1->2 rises out of the stock (its low end cuts): kept,
    // and so is 4->5; only 2->3 and 3->4 are wholly air.
    assert_eq!(spans.len(), 2, "{spans:?}");
    assert_eq!(spans[0], &pts[0..=2]);
    assert_eq!(spans[1], &pts[4..=6]);
    assert_eq!(n.get(), 2);
    let all_air: Vec<Point3> = (0..3).map(|i| Point3::new(i as f64, 14.0, 0.0)).collect();
    assert!(air.spans(&all_air).is_empty());
}

#[test]
fn each_level_holds_one_stepdown_inside_the_one_above() {
    // A 12 mm stock in 1.5 mm steps, 4 levels: floors 10.5, 9, 7.5 and
    // the last one the part itself.
    let f = level_floors(12.0, &ladder(1.5, None), 4);
    assert_eq!(f.len(), 4);
    for (got, want) in f.iter().take(3).zip([10.5, 9.0, 7.5]) {
        assert!((got.expect("held") - want).abs() < 1e-12, "{f:?}");
    }
    assert_eq!(f[3], None, "the last level is the finishing plan");
    assert_eq!(level_floors(12.0, &ladder(1.5, None), 1), vec![None]);
}

#[test]
fn a_held_pass_rides_its_floor_and_keeps_its_stations() {
    let ax = x_axis();
    let bs = basis(&ax).expect("basis");
    let n = Cell::new(0);
    let c = AxisControl::default();
    let air = Air::new(&ax, &bs, AirSpec { stock_r: 10.0, r: 2.0, floor: Some(7.0), above: None, skipped: &n }, &c);
    // Centres at radius 6 (a groove: inside the floor 7 + ball 2) and
    // 11 (above it), at various azimuths and places along X.
    let pts = [Point3::new(0.5, 6.0, 0.0), Point3::new(1.0, 0.0, -6.0), Point3::new(2.0, 11.0, 0.0), Point3::new(3.0, 3.0, 4.0)];
    let held = air.hold(&pts);
    let rho = |q: Point3| q.y.hypot(q.z);
    for (h, q) in held.iter().zip(pts) {
        assert!((h.x - q.x).abs() < 1e-12, "the place along the axis stands");
        assert!((h.y * q.z - h.z * q.y).abs() < 1e-9, "the azimuth stands");
        assert!((rho(*h) - rho(q).max(9.0)).abs() < 1e-9, "{h:?} from {q:?}");
    }
    let free = Air::new(&ax, &bs, AirSpec { stock_r: 10.0, r: 2.0, floor: None, above: None, skipped: &n }, &c);
    assert_eq!(free.hold(&pts), pts.to_vec(), "no floor: the centres as they are");
}

#[test]
fn a_still_level_skips_what_the_level_above_already_swept() {
    let ax = x_axis();
    let bs = basis(&ax).expect("basis");
    let n = Cell::new(0);
    // Floor 7, the level above held at 8: a centre at 10.5 (8 + 2.5)
    // or more was that level's own; 10.4 was held there.
    let spec = AirSpec { stock_r: 20.0, r: 2.5, floor: Some(7.0), above: Some(8.0), skipped: &n };
    let (hi, lo) = (Point3::new(0.0, 10.5, 0.0), Point3::new(1.0, 10.4, 0.0));
    let still = Air::new(&ax, &bs, spec, &AxisControl::default());
    assert!(still.is_air(hi, Point3::new(1.0, 0.0, 11.0)), "both ends the level above's own");
    assert!(!still.is_air(hi, lo), "one end held there: a new move");
    // With a lean - a lead or a lag alone - a pose reads the travel
    // too: only the stock decides.
    for (lead, lag) in [(0.0, 3.0), (2.0, 0.0), (-2.0, 0.0)] {
        let leaning = AxisControl { lead_deg: lead, lag_deg: lag, ..AxisControl::default() };
        assert!(!Air::new(&ax, &bs, spec, &leaning).is_air(hi, Point3::new(1.0, 0.0, 11.0)), "lead {lead}, lag {lag}");
    }
}
