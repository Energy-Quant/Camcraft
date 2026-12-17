//! Pins of the arc fit of the converter (#4648): a chorded circle is cut as
//! arcs that end on plan points, and a cut that a link runs along keeps its
//! chords. Split from `tests.rs` (the 400-line law).

use super::*;

/// #4648: with the op's arc fit, a level ring of chords on a circle (no
/// exact circle in the plan) becomes arcs that end on plan points; without
/// the fit it stays its chords. A square stays its chords with the fit.
#[test]
fn the_arc_fit_cuts_a_chorded_circle_as_arcs_and_a_square_as_chords() {
    let cut = |steps: Vec<Step>, fit: Option<f64>| {
        let plan = Plan::new(steps).unwrap();
        let level = [LevelPlan { plan: &plan, plane: WorkPlane::setup_xy(LEVEL).unwrap(), top_z: None }];
        emit_levels_fitted(&level, EmitHeights::new(CLEAR, 0.0).unwrap(), EmitFeeds::new(1000.0, 300.0).unwrap(), fit).unwrap()
    };
    let round = || vec![entry_at(5.0, 0.0, 3.0), ring(5.0, 72, false), exit()];
    let chords = cut(round(), None);
    let fitted = cut(round(), Some(crate::machining2d::ARC_FIT_TOL));
    let arcs = |e: &Emitted| e.cut_moves.iter().flat_map(|r| &e.path.moves[r.clone()]).filter(|m| m.arc.is_some()).count();
    assert_eq!(arcs(&chords), 0, "no fit: the plan's chords");
    assert!(arcs(&fitted) >= 2, "the fit: arcs, never one full-turn arc: {}", arcs(&fitted));
    assert_move_rules(&fitted.path.moves);
    let cut_of = |e: &Emitted| e.cut_moves[0].clone();
    let last = &fitted.path.moves[cut_of(&fitted).end - 1];
    assert!((last.to.x - 5.0).abs() < 1e-9 && last.to.y.abs() < 1e-9 && (last.to.z - LEVEL).abs() < 1e-9, "the ring ends at its start");
    for m in &fitted.path.moves[cut_of(&fitted)] {
        let r = m.to.x.hypot(m.to.y);
        assert!((r - 5.0).abs() < 1e-9, "each arc ends on a plan point of the ring: {m:?}");
    }
    let sq = Curve::new(vec![pp(0.0, 0.0, 0.0), pp(10.0, 0.0, 0.0), pp(10.0, 10.0, 0.0), pp(0.0, 10.0, 0.0)], None, true, 0, Family::Ring).unwrap();
    let square = cut(vec![entry_at(0.0, 0.0, 3.0), Step::Cut(Cut::new(sq, None).unwrap()), exit()], Some(crate::machining2d::ARC_FIT_TOL));
    assert_eq!(arcs(&square), 0, "a square has no arc to fit");
    assert_eq!(square.cut_moves[0].len(), 4, "the four sides of the square");
}

/// #4648: a stay-down link that runs back along the chords of a fitted cut
/// would cross its arcs (the verifier's crossing law); that cut keeps its
/// chords, and the path has no crossing.
#[test]
fn a_fitted_cut_that_a_link_runs_along_keeps_its_chords() {
    let at = |k: u32| {
        let a = f64::from(k) * std::f64::consts::TAU / 72.0;
        Point2::new(5.0 * a.cos(), 5.0 * a.sin())
    };
    let back: Vec<Point2> = (0..=10).map(at).collect();
    let end = at(10);
    let steps = vec![
        entry_at(5.0, 0.0, 3.0),
        ring(5.0, 72, false),
        Step::Link(Hop::stay(back).unwrap()),
        line((end.x, end.y), (0.0, 0.0)),
        exit(),
    ];
    let plan = Plan::new(steps).unwrap();
    let level = [LevelPlan { plan: &plan, plane: WorkPlane::setup_xy(LEVEL).unwrap(), top_z: None }];
    let tol = crate::machining2d::ARC_FIT_TOL;
    let out = emit_levels_fitted(&level, EmitHeights::new(CLEAR, 0.0).unwrap(), EmitFeeds::new(1000.0, 300.0).unwrap(), Some(tol)).unwrap();
    assert!(crate::verify::crossed_pairs(&out.path, tol).is_empty(), "no crossing");
    assert_eq!(out.path.moves[out.cut_moves[0].clone()].iter().filter(|m| m.arc.is_some()).count(), 0, "the ring keeps its chords");
    assert_eq!(out.cut_moves[0].len(), 72, "each chord of the ring");
    assert_move_rules(&out.path.moves);
}
