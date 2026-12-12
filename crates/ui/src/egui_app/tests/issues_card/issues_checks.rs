//! #5504 (revD slice 10b): the Checks tab of the Issues card. One row for
//! collision, machine travel and fixture, each with a glyph and a word;
//! a check that did not run is never shown as passed.
//! Gate map: covers ui::egui_app::issues_card (checks).
//! Provenance: our own tests over our own UI; no HSMWorks material.

use super::super::operation_state::generate_shallow;
use super::super::pane_fold::{make_stale, seeded};
use super::super::structural::painted;
use super::*;
use crate::egui_app::issues_card::checks::{self, Check, Verdict};

#[test]
fn a_check_that_did_not_run_is_not_shown_as_passed() {
    let mut h = seeded();
    make_stale(&mut h);
    let rows = checks::collect(&h.state().state);
    assert_eq!(rows.iter().map(|r| r.check).collect::<Vec<_>>(), [Check::Collision, Check::Travel, Check::Fixture]);
    // The seed has no machine, and its one operation is stale now: no
    // check judged the program, so none may say passed.
    for r in &rows {
        assert_ne!(r.verdict, Verdict::Passed, "{:?} did not judge everything: {r:?}", r.check);
    }
    let travel = &rows[1];
    assert_eq!(travel.verdict, Verdict::DidNotRun, "{travel:?}");
    assert!(travel.cause.starts_with("No machine"), "{travel:?}");
    open_card(&mut h);
    h.get_by_label("Checks").click();
    h.run_steps(3);
    let texts: Vec<String> = painted(&h).into_iter().map(|(t, _)| t).collect();
    assert!(texts.iter().filter(|t| t.ends_with("did not run")).count() >= 2, "the words show: {texts:?}");
    assert!(!texts.iter().any(|t| t.ends_with(" passed")), "nothing reads passed: {texts:?}");
}

/// The seed's path has collision hits that stop the post: the tab label
/// says "Checks · 1 failed" in words, and the row says failed.
#[test]
fn a_failed_check_is_named_in_the_tab_label() {
    let mut h = seeded();
    open_card(&mut h);
    assert!(h.query_by_label("Checks \u{b7} 1 failed").is_some(), "the label names the failure");
    h.get_by_label("Checks \u{b7} 1 failed").click();
    h.run_steps(3);
    let texts: Vec<String> = painted(&h).into_iter().map(|(t, _)| t).collect();
    assert!(texts.iter().any(|t| t.ends_with(" failed")), "the row says failed: {texts:?}");
}

/// A clean current path: collision passes in the GUI (every operation
/// judged, nothing found), while travel and fixture, with no machine, did
/// not run.
#[test]
fn a_clean_program_shows_collision_passed_in_the_tab() {
    let mut h = seeded();
    generate_shallow(&mut h);
    let rows = checks::collect(&h.state().state);
    assert_eq!(rows[0].verdict, Verdict::Passed, "{rows:?}");
    assert_eq!(rows[2].verdict, Verdict::DidNotRun, "no machine, no fixture check: {rows:?}");
    open_card(&mut h);
    h.get_by_label("Checks").click();
    h.run_steps(3);
    let texts: Vec<String> = painted(&h).into_iter().map(|(t, _)| t).collect();
    assert!(texts.iter().any(|t| t.ends_with(" passed")), "the passed row shows: {texts:?}");
    assert!(texts.iter().any(|t| t == "Collision"), "{texts:?}");
}

/// #4480 with #5504: an operation whose generation failed has no current
/// path, so its old path's hits are not judged and collision did not run
/// (it is not failed by the old path, and never passed).
#[test]
fn a_failed_operation_is_not_judged_by_the_checks() {
    let mut h = seeded();
    let (tx, rx) = std::sync::mpsc::channel();
    h.state_mut().state.gen_jobs.run_with("Contour1", rx);
    h.run_steps(1);
    let err = camcraft_app::commands::CommandError::Machining("Contour1: the test refuses it".into());
    assert!(tx.send(Err(err)).is_ok());
    h.run_steps(3);
    let rows = checks::collect(&h.state().state);
    let collision = &rows[0];
    assert_eq!(collision.verdict, Verdict::DidNotRun, "{collision:?}");
    assert_eq!(collision.cause, "No operation has a current toolpath.", "{collision:?}");
}
