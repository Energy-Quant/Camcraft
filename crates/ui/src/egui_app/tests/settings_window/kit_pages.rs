//! #5957 part 2, slice A: the Updates, AI, Tools and import and Graphics
//! device pages draw on the kit's settings block, check box and value row.
//! Each moved check changes its setting at once, Cancel puts it back, and
//! every page fits the 1280 x 720 shell.
//! Provenance: our own tests over our own window; no vendor material.

use super::*;

/// The check box of `label` flips, and Cancel puts the setting back.
fn flips_and_cancel_restores(section: Section, label: &str, read: fn(&H) -> bool) {
    let dir = temp_dir(&format!("kit-pages-{label}"));
    let mut h = open_on(&dir, section);
    let before = read(&h);
    super::row_check(&h, label).click_accesskit();
    h.run_steps(3);
    assert_ne!(read(&h), before, "{label} changes at once");
    super::press(&mut h, settings::CANCEL);
    assert_eq!(read(&h), before, "Cancel puts {label} back");
    assert!(h.state().state.pending.is_empty(), "a setting, never a command");
}

#[test]
fn the_updates_check_flips_and_cancel_restores_it() {
    flips_and_cancel_restores(Section::Updates, settings::CHECK_FOR_UPDATES, |h| h.state().state.check_for_updates);
}

#[test]
fn the_ai_check_flips_and_cancel_restores_it() {
    flips_and_cancel_restores(Section::Ai, moved::OFFLINE_ONLY, |h| h.state().state.ai_chat.offline_only);
}

#[test]
fn the_holders_check_flips_and_cancel_restores_it() {
    flips_and_cancel_restores(Section::Tools, moved::IMPORT_HOLDERS, |h| h.state().state.import_tool_holders);
}

#[test]
fn the_device_page_shows_its_three_rows_read_only() {
    let dir = temp_dir("kit-pages-device");
    let h = open_on(&dir, Section::Device);
    for label in [settings::ADAPTER, settings::BACKEND, settings::SAMPLES] {
        assert!(h.query_by_label(label).is_some(), "the {label} row is drawn");
    }
}

#[test]
fn the_four_pages_fit_the_shell() {
    let dir = temp_dir("kit-pages-fit");
    let mut h = open_on(&dir, Section::Updates);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 720.0));
    for section in [Section::Updates, Section::Ai, Section::Tools, Section::Device] {
        super::tab(&mut h, section);
        h.run_steps(2);
        for button in [settings::OK, settings::CANCEL, settings::APPLY] {
            let r = window_button(&h, button).rect();
            assert!(screen.contains_rect(r), "{button} stays reachable on {:?}: {r:?}", section.label());
        }
    }
}
