//! Regression checks for the planar removal preview, using only the local demo plate.
use super::*;
use crate::mill::{Command, Job, Origin, StockSpec};
use crate::surfaces::{demo, recognize};
use camcraft_cl::cl::{Move, MoveKind, Toolpath};
use camcraft_geometry::geo2d::Point2;
use std::sync::Arc;

fn draft() -> Job {
    Job::new(Arc::new(recognize(&demo().meshes).unwrap()))
}

fn built() -> Job {
    let mut job = draft();
    job.apply(Command::Build).unwrap();
    job
}

fn built_with(command: Command) -> Job {
    let mut job = draft();
    job.apply(command).unwrap();
    job.apply(Command::Build).unwrap();
    job
}

fn stock(side_mm: f64, origin: Origin) -> Command {
    Command::Stock(StockSpec { side_mm, origin })
}

fn frame(job: &Job, step: usize) -> Frame {
    Request::new(job, step).unwrap().compute().unwrap()
}

fn replace_path(job: &mut Job, edit: impl FnOnce(&mut Vec<Move>)) {
    let mut moves = job.path.as_ref().unwrap().moves.clone();
    edit(&mut moves);
    let total = moves.len();
    job.path = Some(Arc::new(Toolpath::new(moves)));
    if let Some(stats) = job.motion.as_mut() {
        stats.moves = total;
    }
}

#[test]
fn unbuilt_block_has_expected_pitch_volume_and_solid_mesh() {
    let job = draft();
    let frame = frame(&job, 0);
    assert_eq!(
        (frame.step, frame.total, frame.tip, frame.seconds),
        (0, 0, None, 0.)
    );
    assert_eq!(frame.removed_mm3, 0.);
    assert!(frame.comparison.is_none());
    assert!((frame.pitch - 0.3125).abs() < 1e-12);
    let expected = 100. * 70. * (12. + job.setup.cut.ap);
    assert!((frame.remaining_mm3 - expected).abs() < 0.001);
    let document = frame.overlay.isolated.as_ref().unwrap();
    assert!(!document.meshes.is_empty());
    assert!(
        document
            .meshes
            .iter()
            .all(|mesh| mesh.vertices.len() % 3 == 0)
    );
    assert!(
        document
            .meshes
            .iter()
            .flat_map(|mesh| mesh.vertices.iter().flatten())
            .all(|v| v.is_finite())
    );
}

#[test]
fn first_steps_show_plunge_feed_and_free_retract() {
    let job = built();
    let zero = frame(&job, 0);
    let one = frame(&job, 1);
    let two = frame(&job, 2);
    let three = frame(&job, 3);
    assert_eq!(zero.removed_mm3, 0.);
    assert!(one.removed_mm3 > 0. && one.seconds > 0.);
    assert!((one.tip.unwrap()[2] + job.setup.cut.ap).abs() < 1e-6);
    assert!(two.removed_mm3 > one.removed_mm3);
    assert!(two.seconds > one.seconds);
    assert_eq!(three.removed_mm3, two.removed_mm3);
    assert_eq!(three.seconds, two.seconds);
    assert_ne!(three.tip, two.tip);
    assert!(three.tip.unwrap()[2] > 0.);
}

#[test]
fn full_time_matches_feeds_and_backward_recompute_is_deterministic() {
    let job = built();
    let stats = job.motion.unwrap();
    let full = frame(&job, stats.moves);
    let expected = job.seconds + stats.plunge_s;
    assert!((full.seconds - expected).abs() < 1e-6);
    let half_step = stats.moves / 2;
    let half = frame(&job, half_step);
    let again = frame(&job, half_step);
    assert_eq!(half.removed_mm3, again.removed_mm3);
    assert_eq!(half.seconds, again.seconds);
    assert_eq!(half.tip, again.tip);
    assert!(full.removed_mm3 >= half.removed_mm3);
}

#[test]
fn first_straight_sweep_matches_the_analytical_capsule() {
    let job = built();
    let request = Request::new(&job, 2).unwrap();
    let radius = request.radius;
    let frame = request.compute().unwrap();
    let movement = &job.path.as_ref().unwrap().moves[1];
    let length = (movement.to.x - movement.from.x).hypot(movement.to.y - movement.from.y);
    let area = std::f64::consts::PI * radius * radius + 2. * radius * length;
    let perimeter = 2. * length + 2. * std::f64::consts::PI * radius;
    let measured = frame.removed_mm3 / job.setup.cut.ap;
    assert!((measured - area).abs() <= perimeter * frame.pitch + 1e-6);
}

#[test]
fn nominal_window_center_remains_uncut_after_the_full_path() {
    let job = built();
    let total = job.motion.unwrap().moves;
    let request = Request::new(&job, total).unwrap();
    let blank = request.blank;
    let prepared = request.prepare().unwrap();
    let x = -blank.bounds.min.x;
    let y = -blank.bounds.min.y;
    let cell = prepared.dex.col(Point2::new(x, y)).unwrap();
    assert_eq!(prepared.dex.top_at(cell), 0.);
}

#[test]
fn repeating_the_same_cut_adds_time_but_no_extra_volume() {
    let mut job = built();
    replace_path(&mut job, |moves| {
        let cycle = moves[..3].to_vec();
        let traverse = Move::new(MoveKind::Rapid, cycle[2].to, cycle[0].from, None);
        let mut repeated = cycle.clone();
        repeated.push(traverse);
        repeated.extend(cycle);
        *moves = repeated;
    });
    let three = frame(&job, 3);
    let seven = frame(&job, 7);
    assert_eq!(seven.removed_mm3, three.removed_mm3);
    assert!((seven.seconds - 2. * three.seconds).abs() < 1e-9);
}

#[test]
fn work_origin_moves_the_tip_without_moving_the_sample_lattice() {
    let center = built_with(stock(0., Origin::Center));
    let corner = built_with(stock(0., Origin::Corner));
    let total = center.motion.unwrap().moves;
    assert_eq!(total, corner.motion.unwrap().moves);
    let center_frame = frame(&center, total);
    let corner_frame = frame(&corner, total);
    assert_eq!(center_frame.removed_mm3, corner_frame.removed_mm3);
    let a = center_frame.tip.unwrap();
    let b = corner_frame.tip.unwrap();
    assert_ne!(a, b);
    assert!((b[0] - a[0] - 50.).abs() < 1e-9);
    assert!((b[1] - a[1] - 35.).abs() < 1e-9);
    assert_eq!(a[2], b[2]);
}

#[test]
fn clearance_changes_only_time_and_side_allowance_expands_the_block() {
    let low = built_with(Command::Clearance(5.));
    let high = built_with(Command::Clearance(15.));
    let total = low.motion.unwrap().moves;
    let low_frame = frame(&low, total);
    let high_frame = frame(&high, total);
    assert_eq!(low_frame.removed_mm3, high_frame.removed_mm3);
    assert!(high_frame.seconds > low_frame.seconds);

    let plain = frame(&draft(), 0);
    let mut wide_job = draft();
    wide_job.apply(stock(4., Origin::Center)).unwrap();
    let wide = frame(&wide_job, 0);
    assert!(wide.remaining_mm3 > plain.remaining_mm3);
    let expected = 108. * 78. * (12. + wide_job.setup.cut.ap);
    assert!((wide.remaining_mm3 - expected).abs() < 0.001);
}

#[test]
fn posed_disconnected_unsafe_or_missing_paths_fail_closed() {
    assert!(Request::new(&draft(), 1).is_err());

    let mut posed = built();
    replace_path(&mut posed, |moves| {
        moves[0].axis = Some([0., 0., 1.]);
    });
    assert!(Request::new(&posed, 1).unwrap().compute().is_err());

    let mut disconnected = built();
    replace_path(&mut disconnected, |moves| {
        moves[1].from.x += 0.25;
    });
    assert!(Request::new(&disconnected, 1).unwrap().compute().is_err());

    let mut unsafe_retract = built();
    replace_path(&mut unsafe_retract, |moves| {
        let mut end = moves[2].to;
        end.x += 1.;
        moves[2].to = end;
        moves[3].from = end;
    });
    assert!(Request::new(&unsafe_retract, 3).unwrap().compute().is_err());

    let mut missing = built();
    replace_path(&mut missing, |moves| {
        moves.remove(2);
    });
    assert!(Request::new(&missing, 2).unwrap().compute().is_err());
}

#[test]
fn clipped_edge_cells_contribute_only_their_true_area() {
    let blank = built_with(stock(0.5, Origin::Corner)).blank().unwrap();
    let [x, y, _] = blank.size();
    let mut dex = Dexel::block(0., 0., x, y, 0., 3.).unwrap();
    let p = Point3::new(x / 2., y / 2., -0.5);
    dex.cut_chord(p, p, 200.);
    let (_, removed) = mesh::build(blank, &dex, None).unwrap();
    assert!((removed - x * y * 0.5).abs() < 1e-6);
}

#[test]
fn comparison_preserves_motion_facts_and_refinement_is_half_pitch() {
    let job = built();
    let step = 2;
    let plain = Request::new(&job, step)
        .unwrap()
        .with_comparison(None)
        .compute()
        .unwrap();
    assert!(plain.comparison.is_none());
    let mapped = Request::new(&job, step)
        .unwrap()
        .with_comparison(Some(0.05))
        .compute()
        .unwrap();
    let comparison = mapped.comparison.unwrap();
    assert_eq!(mapped.removed_mm3, plain.removed_mm3);
    assert_eq!(mapped.remaining_mm3, plain.remaining_mm3);
    assert_eq!(mapped.seconds, plain.seconds);
    assert_eq!(mapped.tip, plain.tip);
    assert_eq!(comparison.tolerance_mm, 0.05);
    assert_eq!(comparison.fine_pitch, mapped.pitch * 0.5);

    let wide = Request::new(&job, step)
        .unwrap()
        .with_comparison(Some(0.1))
        .compute()
        .unwrap()
        .comparison
        .unwrap();
    assert_eq!(wide.coarse, comparison.coarse);
    assert_eq!(wide.fine, comparison.fine);
    assert_eq!(wide.fine_pitch, comparison.fine_pitch);
    assert_eq!(wide.fine_removed_mm3, comparison.fine_removed_mm3);
    assert_eq!(wide.shifted, comparison.shifted);
    assert_eq!(wide.shifted_removed_mm3, comparison.shifted_removed_mm3);
    assert!(wide.shifted_removed_mm3 > 0.);
    assert_eq!(comparison.detail, Detail::NoHint);
}

fn slit(low: f32, high: f32) -> Comparison {
    let mut plate = demo();
    for p in &mut plate.meshes[0].vertices {
        if p[1].abs() == 10. {
            p[1] = if p[1] < 0. { low } else { high };
        }
    }
    let job = Job::new(Arc::new(recognize(&plate.meshes).unwrap()));
    Request::new(&job, 0)
        .unwrap()
        .with_comparison(Some(0.05))
        .compute()
        .unwrap()
        .comparison
        .unwrap()
}

#[test]
fn phase_finds_a_through_slit_missed_at_both_centered_pitches() {
    let c = slit(-0.03125, 0.03125);
    assert_eq!((c.coarse.outside_mm3, c.fine.outside_mm3), (0., 0.));
    // At h = 5/16 only y=0 crosses the opening. x = k*h, -51 <= k <= 51.
    // 103 whole cells at 12.8 mm, not the true 32 * 0.0625 * 12.8 = 25.6 mm3.
    assert!((c.shifted.outside_mm3 - 128.75).abs() < 1e-6);
    assert_eq!(c.shifted.unknown_mm2, 0.);
    assert_eq!(c.shifted_removed_mm3, 0.);
    assert!(matches!(
        c.detail,
        Detail::Narrow {
            body: 1,
            gap_mm: 0.0625,
            ..
        }
    ));
}

#[test]
fn a_slit_between_all_three_lattices_still_warns_from_the_outline() {
    let c = slit(0.0234375, 0.0546875);
    for d in [c.coarse, c.fine, c.shifted] {
        assert_eq!(d.outside_mm3, 0.);
    }
    assert!(matches!(
        c.detail,
        Detail::Narrow {
            body: 1,
            gap_mm: 0.03125,
            ..
        }
    ));
}

#[test]
fn shifted_partial_cells_partition_the_original_blank() {
    let blank = draft().blank().unwrap();
    let dex = grid(blank, 0., false, 3., Phase::Shifted).unwrap();
    assert_eq!(mesh::area(&dex, 0, 0, 100., 70.), 2.25);
    assert_eq!(mesh::area(&dex, dex.nx - 1, dex.ny - 1, 100., 70.), 6.25);
    let total: f64 = (0..dex.cells())
        .map(|k| mesh::area(&dex, k % dex.nx, k / dex.nx, 100., 70.))
        .sum();
    assert_eq!(total, 7000.);
    assert!(mesh::build(blank, &dex, None).is_err());
}

#[test]
fn invalid_comparison_tolerance_fails_closed() {
    let job = built();
    for tolerance in [0., f64::NAN] {
        assert!(
            Request::new(&job, 0)
                .unwrap()
                .with_comparison(Some(tolerance))
                .compute()
                .is_err()
        );
    }
}

#[test]
fn explicit_cancel_flag_stops_preparation_before_a_result() {
    let job = built();
    let flag = Arc::new(std::sync::atomic::AtomicBool::new(true));
    assert!(
        Request::new(&job, 1)
            .unwrap()
            .with_cancel(flag)
            .compute()
            .is_err()
    );
}

#[test]
fn chain_budget_is_shared_and_near_exhaustion_fails_closed() {
    let job = built();
    let request = Request::new(&job, 2).unwrap();
    let [dx, dy, _] = request.blank.size();
    let mut dex = Dexel::block(0., 0., dx, dy, 0., 1.).unwrap();
    let path = request.path.clone().unwrap();
    let mut spent = MAX_CANDIDATE_CELLS - 1;
    assert!(
        request
            .sweep(
                &mut dex,
                &path,
                request.safe_z,
                request.radius,
                2,
                &mut spent
            )
            .is_err()
    );
}
