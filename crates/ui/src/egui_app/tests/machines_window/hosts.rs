//! #6570: the Machines window and the dock's Machines tab, open at the same
//! time, and the hover words of the primary action in both.
//! Provenance: our own window law; no HSMWorks material involved.
//!
//! Gate map: covers ui::egui_app::machines_window and ui::egui_app::machines_pane.

use super::*;
use crate::egui_app::machines_pane::{CANNOT_ASSIGN, IN_WINDOW, SHOW_WINDOW};
use crate::shortcut_keys::chord;

/// The words that the last frame painted.
fn painted(h: &H) -> Vec<String> {
    let (mut texts, mut todo) = (Vec::new(), h.output().shapes.iter().map(|s| s.shape.clone()).collect::<Vec<_>>());
    while let Some(s) = todo.pop() {
        match s {
            egui::Shape::Vec(v) => todo.extend(v),
            egui::Shape::Text(t) => texts.push(t.galley.text().to_owned()),
            _ => {}
        }
    }
    texts
}

fn assert_no_id_clash(h: &H) {
    let clash: Vec<String> = painted(h).into_iter().filter(|t| t.contains("use of") && t.contains(" ID ")).collect();
    assert!(clash.is_empty(), "{clash:?}");
}

/// The window on its Library page, with the dock's Machines tab in front too.
fn both() -> H {
    let mut h = library_page();
    h.ctx.options_mut(|o| o.warn_on_id_clash = true);
    h.state_mut().dock.apply(crate::state::LayoutRequest::Toggle(crate::state::Panel::Machines));
    h.run_steps(10);
    assert!(h.state().dock.is_open(&Tab::Machines));
    h
}

/// With both open there is one search box, one list and one editor, in the
/// window; the dock tab says where they are.
#[test]
fn the_dock_tab_leaves_the_library_to_the_open_window() {
    let mut h = both();
    h.get_by_label(IN_WINDOW);
    assert_no_id_clash(&h);
    assert_eq!(h.query_all_by_role_and_label(Role::TextInput, library::SEARCH).count(), 1);
    type_into(&mut h, library::SEARCH, "haas dm");
    assert_eq!(h.state().state.machines_pane.browse.query, "haas dm");
    assert!(h.get_by_role_and_label(Role::TextInput, library::SEARCH).accesskit_node().is_focused());
    assert_no_id_clash(&h);
    click_machine(&mut h, "Haas DM-1");
    act(&mut h, "Duplicate");
    assert_eq!(h.query_all_by_label("Close editor").count(), 1, "one editor");
    assert_no_id_clash(&h);

    // The window closes: the tab draws the page again, the same draft in it.
    h.state_mut().state.machines_pane.window = None;
    h.run_steps(5);
    assert!(h.query_by_label(IN_WINDOW).is_none());
    assert_eq!(h.query_all_by_role_and_label(Role::TextInput, library::SEARCH).count(), 1);
    assert_eq!(h.query_all_by_label("Close editor").count(), 1);
    assert_no_id_clash(&h);
}

/// On a screen with room beside the window, the button of the dock tab brings
/// the window in front of a window that was opened after it.
#[test]
fn show_window_brings_the_window_to_the_front() {
    let mut h = library_at(Vec2::new(1920.0, 1080.0), None);
    h.state_mut().dock.apply(crate::state::LayoutRequest::Toggle(crate::state::Panel::Machines));
    h.state_mut().state.shortcuts_open = true;
    h.run_steps(10);
    let at = h.get_by_role_and_label(Role::Button, SHOW_WINDOW).rect().center();
    assert!(!card(h.ctx.content_rect()).contains(at), "the button stands beside the window");
    click_steps(&mut h, at);
    assert!(h.state().state.pending.is_empty(), "a view control");
    // Escape closes the top window only.
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    let st = &h.state().state;
    assert!(st.machines_pane.window.is_none() && st.shortcuts_open, "the Machines window was the top one");
}

/// Hover the button `label` and read whether `words` show.
fn hover_shows(h: &mut H, label: &str, words: &str) {
    let at = h.get_by_role_and_label(Role::Button, label).rect().center();
    h.input_mut().events.push(Event::PointerMoved(at + Vec2::new(3.0, 0.0)));
    h.run_steps(2);
    h.input_mut().events.push(Event::PointerMoved(at));
    h.run_steps(90);
    let texts = painted(h);
    assert!(texts.iter().any(|t| t == words), "{label}: {words:?} not in the hover");
    h.input_mut().events.push(Event::PointerMoved(egui::pos2(2.0, 2.0)));
    h.run_steps(30);
    let texts = painted(h);
    assert!(words.starts_with("Cannot") || !texts.iter().any(|t| t == words), "{words:?} shows on the hover only");
}

/// The primary action says on hover why it is shut, or that an undo takes it
/// back; in the window's footer and in the dock tab.
#[test]
fn the_primary_action_says_its_reason_or_its_undo_on_hover() {
    let undo = format!("Make this the setup's machine ({} undoes it)", chord("Z"));
    for dock in [false, true] {
        let mut h = library_page();
        if dock {
            h.state_mut().state.machines_pane.window = None;
            h.state_mut().dock.apply(crate::state::LayoutRequest::Toggle(crate::state::Panel::Machines));
            h.run_steps(10);
        }
        open_groups(&mut h);
        let done = h.state().state.history.done_len();
        hover_shows(&mut h, "Use for Setup1", library::PICK_FIRST);
        click_machine(&mut h, "Lathe");
        hover_shows(&mut h, "Use for Setup1", &undo);
        // The hover layer does not take the click.
        let at = h.get_by_role_and_label(Role::Button, "Use for Setup1").rect().center();
        click_steps(&mut h, at);
        assert_eq!(mounted(&h), camcraft_app::posting::builtin_path("Lathe"), "dock {dock}");
        hover_shows(&mut h, "Use for Setup1", "Cannot assign: it is already this setup's machine");
        click_steps(&mut h, at);
        assert_eq!(h.state().state.history.done_len(), done + 1, "dock {dock}: one mount, and a shut button takes no click");
    }
}

/// While a draft has the detail's place, the reason that shuts the action
/// stays in view with the name of the machine it is about.
#[test]
fn the_reason_stays_in_view_while_a_draft_is_open() {
    let dir = user_dir("library_reason");
    std::fs::write(dir.join("broken.mch"), "{}").expect("write");
    let mut h = library_at(Vec2::new(1280.0, 720.0), Some(dir.clone()));
    open_groups(&mut h);
    h.state_mut().state.pending.push_back(CommandKind::UseCatalogueMachine(MachineSource::Builtin("Lathe")));
    h.run_steps(3);
    click_machine(&mut h, "Lathe");
    act(&mut h, "Duplicate");
    h.get_by_label("Close editor");
    h.get_by_label("Lathe - Cannot assign: it is already this setup's machine");
    let bad = h.state().state.machines_pane.list.as_ref().and_then(|l| l.iter().find(|e| !e.is_valid()).cloned()).expect("listed");
    click_label(&mut h, &row_label(&bad));
    h.get_by_label(&format!("{} - {CANNOT_ASSIGN}", bad.name));
    click_machine(&mut h, "Haas DM-1");
    assert_eq!(h.query_all_by_label_contains("Cannot assign").count(), 0, "nothing shuts it");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The detail card names where the machine comes from: shipped, or a file.
#[test]
fn the_detail_names_the_source() {
    let mut h = library_page();
    click_machine(&mut h, "Haas DM-1");
    h.get_by_label("built-in");
}
