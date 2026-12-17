//! #6570: machine selection and setup are in the Machines window, not in
//! Properties. Pins: each door opens the window for its setup; the window
//! holds the setup's machine controls and the catalogue; Properties holds
//! no machine control. Provenance: our own window law.

use super::*;
use crate::egui_app::machines_window::{IN_WINDOW, TITLE};
use crate::state::SetupPage;

type H = Harness<'static, ShellUi>;

/// The right edge of the window's left column (the setup's machine) in the
/// 1280 px shell: the window is centred and its two columns split at its
/// middle, so the catalogue starts right of this line.
pub(super) const LEFT_COL_MAX_X: f32 = 660.0;
/// The left edge of the window's left column. The window overlaps the
/// Browser leaf's right edge; the Browser's own rows start far left of this.
pub(super) const LEFT_COL_MIN_X: f32 = 216.0;

/// Whether `r` stands in the window's left column: right of the Browser
/// leaf, left of the split, under the ribbon. The catalogue repeats some
/// words ("Clear", "Source"); this keeps a test on the setup's own column.
pub(super) fn in_left_column(_h: &H, r: egui::Rect) -> bool {
    // The window's first rows stand above the dock body, in the ribbon's rows.
    r.left() >= LEFT_COL_MIN_X && r.center().x < LEFT_COL_MAX_X && r.center().y > 50.0
}

/// The rects of the widgets named `label` in the window's left column. The
/// ribbon has a group label "Edit" in the rows that the window covers, so
/// that one name counts only under the dock's top.
pub(super) fn left_rects(h: &H, label: &str) -> Vec<egui::Rect> {
    let dock_top = h.state().dock.body_of(&Tab::Browser).expect("the browser leaf").top();
    let ribbon_twin = label == "Edit";
    h.query_all_by_label(label)
        .map(|n| n.rect())
        .filter(|r| in_left_column(h, *r) && !(ribbon_twin && r.center().y < dock_top))
        .collect()
}

/// The room of the window's left column at the harness's size.
pub(super) fn left_column_room(h: &H) -> egui::Rect {
    let browser = h.state().dock.body_of(&Tab::Browser).expect("the browser leaf");
    egui::Rect::from_min_max(egui::pos2(LEFT_COL_MIN_X, browser.top()), egui::pos2(LEFT_COL_MAX_X, h.ctx.content_rect().bottom()))
}

/// Whether the window's left column draws a widget named `label`.
pub(super) fn has_left(h: &H, label: &str) -> bool {
    !left_rects(h, label).is_empty()
}

/// Click the copy of `label` in the window's left column.
pub(super) fn click_left(h: &mut H, label: &str) {
    let at = left_rects(h, label).first().unwrap_or_else(|| panic!("{label:?} is not in the window's left column")).center();
    super::machines_pane::click_steps(h, at);
}

/// Open the window for `setup` the way the Browser's Machine node does.
pub(super) fn open_window(h: &mut H, setup: &str) {
    crate::actions::target(&mut h.state_mut().state, UiTarget::SetupNode(setup.into(), SetupPage::Machine));
    h.run_steps(3);
    assert_eq!(h.state().state.machines_pane.window.as_deref(), Some(setup), "the window is open for {setup}");
}

/// Close the window with Escape (the title row's Close shares its name with
/// the page footer's), as the user can.
pub(super) fn close_window(h: &mut H) {
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.state().state.machines_pane.window.is_none(), "Escape closed the window");
}

fn with_setup() -> H {
    let mut h = Harness::builder().with_size(Vec2::new(1280.0, 720.0)).build_ui_state(frame, ShellUi::seeded());
    h.state_mut().state.pending.push_back(CommandKind::CreateSetup { name: None, datum_from: None });
    h.run_steps(2);
    h
}

#[test]
fn the_window_is_closed_on_a_fresh_state() {
    let mut h = with_setup();
    h.run_steps(2);
    assert!(h.state().state.machines_pane.window.is_none());
    assert!(h.query_by_label("Use for this setup").is_none());
}

#[test]
fn the_setup_machine_node_opens_the_window_and_keeps_the_properties_subject() {
    let mut h = with_setup();
    let before = h.state().state.ui_target.clone();
    crate::actions::target(&mut h.state_mut().state, UiTarget::SetupNode("Setup1".into(), SetupPage::Machine));
    h.run_steps(3);
    assert_eq!(h.state().state.machines_pane.window.as_deref(), Some("Setup1"));
    assert_eq!(h.state().state.ui_target, before, "Properties keeps its subject");
    assert!(h.query_by_label("This setup has its own machine").is_some(), "the setup's machine page is in the window");
    assert!(h.query_by_label("Machine library").is_some());
    assert!(h.query_all_by_label("Refresh").count() >= 1);
}

#[test]
fn properties_shows_no_machine_control_for_the_machine_page() {
    let mut h = with_setup();
    h.state_mut().state.ui_target = UiTarget::SetupNode("Setup1".into(), SetupPage::Machine);
    h.run_steps(3);
    assert!(h.query_by_label(IN_WINDOW).is_some());
    for control in ["Machine library", "Load other", "Load machine (.mch)", "Choose machine", "Use for this setup"] {
        assert!(h.query_by_label(control).is_none(), "{control:?} is not in Properties");
    }
}

#[test]
fn the_window_close_drops_it_and_queues_nothing() {
    let mut h = with_setup();
    h.state_mut().state.open_machines_window("Setup1");
    h.run_steps(3);
    let queued = h.state().state.pending.len();
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.state().state.machines_pane.window.is_none());
    assert_eq!(h.state().state.pending.len(), queued);
    let _ = TITLE;
}

/// The window law's layout check: the setup's machine controls stack top
/// to bottom in the left column, the catalogue stands right of them, and
/// the actions pass the #6191 fit rule.
#[test]
fn layout_window_machines_setup() {
    let _g = snapshot_guard();
    let mut h = with_setup();
    open_window(&mut h, "Setup1");
    let room = left_column_room(&h);
    let left_rect = |h: &H, a: &str| {
        left_rects(h, a)
            .first()
            .copied()
            .unwrap_or_else(|| panic!("Machines window: no widget labelled {a:?} in the left column"))
    };
    // The refresh button stands beside the combo, so it is not in the stack.
    let stack = ["This setup has its own machine", "Machine library", "Load machine (.mch)"];
    let tops: Vec<f32> = stack
        .iter()
        .map(|a| {
            let r = left_rect(&h, a);
            assert!(r.left() >= room.left() - 1.0 && r.right() <= room.right() + 1.0, "{a:?} {r:?} leaves the left column {room:?}");
            r.top()
        })
        .collect();
    assert!(tops.windows(2).all(|w| w[0] < w[1]), "{stack:?} stack top to bottom: {tops:?}");
    let lib = left_rect(&h, "Machine library");
    let refresh = left_rect(&h, "Refresh machine list");
    assert!(refresh.left() > lib.left(), "Refresh right of the combo: {lib:?} {refresh:?}");
    assert!(
        h.query_all_by_label("Refresh").any(|n| n.rect().center().x >= 640.0),
        "the catalogue stands right of the setup's column"
    );
    let room = left_column_room(&h);
    super::fit_rule::assert_reachable(&mut h, "Machines window", room, &["Refresh machine list", "Load machine (.mch)"]);
}
