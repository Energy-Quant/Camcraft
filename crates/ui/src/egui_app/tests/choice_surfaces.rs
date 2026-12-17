//! #6302 slice G5: the Stock page's shape choice (a kit choice since the
//! radio buttons left) in the real shell: a pick writes its value, a click
//! on the option already chosen changes nothing and marks nothing, and a
//! value that matches no option shows none as chosen and stays as it is.
//! Gate map: covers ui::egui_app::stock_page, ui::egui_app::layout::segments.
//! Provenance: our own page law over the real shell.

use super::*;
use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::NodeT;

type H = Harness<'static, ShellUi>;

fn stock_page() -> H {
    let mut h = shell_harness();
    h.state_mut().state.ui_target = UiTarget::Stock;
    h.run_steps(3);
    h
}

fn on(h: &H, label: &str) -> bool {
    h.get_by_role_and_label(Role::Button, label).accesskit_node().toggled() == Some(Toggled::True)
}

#[test]
fn the_stock_shape_choice_writes_the_pick_and_ignores_the_chosen_one() {
    let mut h = stock_page();
    assert!(on(&h, "Box") && !on(&h, "Cylinder"), "the box is chosen at first");
    h.get_by_role_and_label(Role::Button, "Cylinder").click();
    h.run_steps(3);
    assert_eq!(h.state().state.stock_ui.shape, 1);
    assert!(on(&h, "Cylinder") && !on(&h, "Box"));
    let doc = h.state().state.doc_version;
    h.get_by_role_and_label(Role::Button, "Cylinder").click();
    h.run_steps(3);
    assert_eq!(h.state().state.stock_ui.shape, 1, "the same pick changes nothing");
    assert_eq!(h.state().state.doc_version, doc, "and marks nothing");
    assert!(h.state().state.pending.is_empty(), "the pick is a draft: it queues no command");
}

#[test]
fn a_stock_shape_that_matches_no_option_shows_none_chosen_and_is_kept() {
    let mut h = stock_page();
    h.state_mut().state.stock_ui.shape = 9;
    h.run_steps(4);
    for label in ["Box", "Cylinder", "From model"] {
        assert!(!on(&h, label), "{label} is not chosen for an unknown shape");
    }
    assert_eq!(h.state().state.stock_ui.shape, 9, "a draw never writes the first option");
}

/// The Units line above the shape choice: the label sits on the middle of
/// its segments (it sat about 4 px above it), and a pick queues `SetUnits`
/// with the unit that was picked.
#[test]
fn the_units_line_is_centred_and_its_pick_queues_the_unit() {
    let mut h = stock_page();
    let label = h
        .get_by(|n| n.role() == Role::Label && (n.label().as_deref() == Some("Units") || n.value().as_deref() == Some("Units")))
        .rect();
    let seg = h.get_by_role_and_label(Role::Button, "Millimeters").rect();
    assert!((label.center().y - seg.center().y).abs() <= 1.0, "label {label:?} against segment {seg:?}");
    assert!(on(&h, "Millimeters") && !on(&h, "Inches"), "the document starts in millimeters");
    h.pick_choice("Units", "Inches");
    assert_eq!(h.state().state.units(), camcraft_app::units::Unit::Inches, "Inches writes inches");
    assert!(on(&h, "Inches") && !on(&h, "Millimeters"));
    h.pick_choice("Units", "Millimeters");
    assert_eq!(h.state().state.units(), camcraft_app::units::Unit::Millimeters, "Millimeters writes millimeters");
}
