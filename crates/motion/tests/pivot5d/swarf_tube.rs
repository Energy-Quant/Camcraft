//! The pivot law on the open tube under both swarf kinds, split from
//! `pivot5d.rs` (#6232) with the helper it needs: the swept flank guard
//! refuses the tube by name (its link re-entry plunges at the rims cross
//! the wall, #6265), and the pivot law is read on the path it refused.
//!
//! Gate map (M4.4): covers camcraft_motion::multiaxis (stamp, swarf).
//! Provenance: our own fixture and law (`pivot5d.rs`); no vendor material.

use super::*;

#[path = "../multiaxis/swarf_refused.rs"]
mod swarf_refused;
use swarf_refused::posted_or_refused;

#[test]
fn swarf_balls_are_the_swarf_raster_balls() {
    let blade = tube();
    let p = finish(FinishPattern::Parallel, 11.0, -11.0);
    let f = ruling::analyze(&blade).unwrap();
    let plan = finishing3d::swarf(&blade, &p, f.ux, f.uy).unwrap();
    let got = posted_or_refused(swarf5d(&blade, &p, &control()));
    assert_pivot("swarf tube", measure(&planned_segments(&plan, R), &got, &blade, R));
    let plan = finishing3d::swarf_multi(&blade, &p, f.ux, f.uy, 2).unwrap();
    let got = posted_or_refused(swarf5d_advanced(&blade, &p, &control(), 2));
    report("  (plan itself) adv swarf", measure(&planned_segments(&plan, R), &plan, &blade, R));
    assert_pivot("advanced swarf tube", measure(&planned_segments(&plan, R), &got, &blade, R));
}
