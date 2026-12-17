//! #7342, the property panel: Rotary Flow's tool lead/lag angles and
//! its lateral shift are one or the other. A stated lean disables the
//! shift row, a stated shift disables the lead and lag rows, each with
//! its one-line reason; a project that states both keeps both open and
//! says generate refuses it. Asserted structurally per
//! crates/ui/AGENTS.md (labels, enabled state); no pixels.
//! Provenance: our own page law (the reporter's decision on #7342); no
//! vendor material.

use super::*;
use camcraft_app::operation::OpParams;
use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;

use super::super::dialog_tests::page;
use super::super::rotary_flow_lean::{BOTH, LEAN_OFF, SHIFT_OFF, lean_lock};
use super::rotary_flow_page::opened_flow;

/// The flow page with the draft's lead, lag and shift set.
fn flow_with(lead: f64, lag: f64, shift: f64) -> State {
    let mut state = opened_flow();
    let OpParams::RotaryFlow { lead_deg, lag_deg, lateral_shift, .. } = &mut state.op_ui.params else {
        panic!("the opened op is a Rotary Flow");
    };
    (*lead_deg, *lag_deg, *lateral_shift) = (lead, lag, shift);
    state
}

/// Whether the row named `label` draws enabled.
fn enabled(h: &Harness<'static, State>, label: &str) -> bool {
    !h.get_by_role_and_label(Role::Label, label).accesskit_node().is_disabled()
}

fn shows(h: &Harness<'static, State>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

#[test]
fn the_lock_follows_the_values() {
    let l = lean_lock(0.0, 0.0, 0.0);
    assert!(!l.shift_off && !l.lean_off && !l.both, "nothing stated: both open");
    for (lead, lag) in [(10.0, 0.0), (0.0, -4.0)] {
        let l = lean_lock(lead, lag, 0.0);
        assert!(l.shift_off && !l.lean_off && !l.both, "a lean holds the shift off: {l:?}");
        let l = lean_lock(lead, lag, 1.0);
        assert!(!l.shift_off && !l.lean_off && l.both, "both stated: both open, flagged: {l:?}");
    }
    let l = lean_lock(0.0, 0.0, -1.5);
    assert!(!l.shift_off && l.lean_off && !l.both, "a shift holds the lean off: {l:?}");
}

#[test]
fn a_stated_lean_disables_the_shift_row_with_its_reason() {
    for (lead, lag) in [(10.0, 0.0), (0.0, 5.0)] {
        let mut h = page(flow_with(lead, lag, 0.0));
        h.run();
        assert!(!enabled(&h, "Lateral shift"), "lead {lead} lag {lag}: the shift row is off");
        for label in ["Tool lead angle", "Tool lag angle", "Max tilt"] {
            assert!(enabled(&h, label), "{label} stays on");
        }
        assert!(shows(&h, SHIFT_OFF) && !shows(&h, LEAN_OFF) && !shows(&h, BOTH), "the shift's reason only");
    }
}

#[test]
fn a_stated_shift_disables_the_lead_and_lag_rows_with_its_reason() {
    let mut h = page(flow_with(0.0, 0.0, 1.0));
    h.run();
    assert!(enabled(&h, "Lateral shift"), "the shift row stays on");
    assert!(!enabled(&h, "Tool lead angle") && !enabled(&h, "Tool lag angle"), "the lean rows are off");
    assert!(enabled(&h, "Max tilt"), "the max tilt is not a lean");
    assert!(shows(&h, LEAN_OFF) && !shows(&h, SHIFT_OFF) && !shows(&h, BOTH), "the lean's reason only");
}

#[test]
fn a_project_with_both_keeps_both_open_and_says_generate_refuses() {
    let mut h = page(flow_with(10.0, 0.0, 1.0));
    h.run();
    for label in ["Lateral shift", "Tool lead angle", "Tool lag angle"] {
        assert!(enabled(&h, label), "{label} stays open so it can be cleared");
    }
    assert!(shows(&h, BOTH) && !shows(&h, LEAN_OFF) && !shows(&h, SHIFT_OFF), "the both line only");
}

#[test]
fn nothing_stated_keeps_every_row_open_and_silent() {
    let mut h = page(flow_with(0.0, 0.0, 0.0));
    h.run();
    for label in ["Lateral shift", "Tool lead angle", "Tool lag angle", "Max tilt"] {
        assert!(enabled(&h, label), "{label} is open");
    }
    assert!(!shows(&h, LEAN_OFF) && !shows(&h, SHIFT_OFF) && !shows(&h, BOTH), "no reason line");
}

/// #7342 evidence for the PR body: the whole window on the Passes tab
/// with a lead, a shift and both stated, dark and light, as
/// `<tag>_<theme>_<case>.png`. Run on main for "before" (the file copied
/// there, its imports of this PR's module cut) and here for "after".
/// Opt-in: writes PNGs only when `CAMCRAFT_7342_SHOTS_OUT` names a folder.
#[test]
#[ignore = "evidence generator: opt-in with CAMCRAFT_7342_SHOTS_OUT"]
fn render_flow_lean_evidence_7342() {
    let _gpu = crate::headless_gpu::gpu_guard(); // #3605: the kittest renderer makes devices
    let Some(out) = std::env::var_os("CAMCRAFT_7342_SHOTS_OUT").map(std::path::PathBuf::from) else { return };
    let tag = std::env::var("CAMCRAFT_7342_SHOTS_TAG").unwrap_or_else(|_| "after".into());
    let _ = std::fs::create_dir_all(&out);
    for theme in ["dark", "light"] {
        for (case, lead, shift) in [("lead", 10.0, 0.0), ("shift", 0.0, 1.0), ("both", 10.0, 1.0)] {
            let mut sh = ShellUi::blank();
            sh.state = flow_with(lead, 0.0, shift);
            let mut h = Harness::builder().with_size(Vec2::new(1366.0, 900.0)).build_ui_state(frame, sh);
            theme_set(&mut h.state_mut().state.session_prefs, &ThemeRef::Named(theme.to_owned()));
            crate::actions::target(&mut h.state_mut().state, UiTarget::Operation("Op".into()));
            h.state_mut().state.op_tab = super::super::op_tabs::SEC_PASSES;
            if let OpParams::RotaryFlow { lead_deg, lateral_shift, .. } = &mut h.state_mut().state.op_ui.params {
                (*lead_deg, *lateral_shift) = (lead, shift);
            }
            h.run_steps(6);
            h.render().expect("render").save(out.join(format!("{tag}_{theme}_{case}.png"))).expect("save image");
        }
    }
}
