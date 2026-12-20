//! Analytic witness points for the synthetic stock account, in millimetres.
use super::*;

fn time(s: &Stock, x: f64, y: f64, z: f64) -> u16 {
    let cell = |a: f64, dim: usize| ((a - LOW[dim]) / s.pitch).floor() as usize;
    s.first_cut[(cell(z, 2) * s.n + cell(y, 1)) * s.n + cell(x, 0)]
}

#[test]
fn cuts_mid_chord_once_and_leaves_the_ball_floor_and_air_alone() -> Fallible<()> {
    let mut s = Stock::new(0.75);
    let p = [-12., 0., 40., 0., 0.];
    let q = [12., 0., 40., 0., 0.];
    s.sweep(p, q, 7)?;
    s.sweep(q, p, 8)?;
    assert_eq!(time(&s, 0., 0., 43.), 7);
    assert_eq!(time(&s, 0., 2.6, 40.6), KEEP);
    assert_eq!(time(&s, 0., 0., 64.), KEEP);
    assert_eq!(time(&s, 85., 85., 50.), 0);
    Ok(())
}

#[test]
fn tilting_flute_cuts_the_actual_side_and_not_the_vertical_column() -> Fallible<()> {
    let mut s = Stock::new(0.75);
    // A=-30 C=-90 leans the shank toward +X. The mid-flute is at (8,0,43.86).
    s.stamp([0., 0., 30., -30., -90.], 1)?;
    assert_eq!(time(&s, 8., 0., 44.), 1);
    assert_eq!(time(&s, 0., 0., 44.), KEEP);
    assert_eq!(time(&s, -8., 0., 44.), KEEP);
    Ok(())
}

#[test]
fn reject_ambiguous_winding_and_non_finite_pose() {
    let p = [0., 0., 104., 0., 0.];
    assert!(simulate(&[p, [0., 0., 104., 0., 180.]], 0.75).is_err());
    assert!(simulate(&[p, [0., f64::NAN, 104., 0., 0.]], 0.75).is_err());
}
