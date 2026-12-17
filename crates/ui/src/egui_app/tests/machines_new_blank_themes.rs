//! #5962 / #5546: the "New blank" next-step button on every kit theme. The
//! button takes the kit's primary look, so its ink and fill come from the
//! kit palette of the theme (`form_primary_fill`, `on_accent`). Every kit
//! built-in theme reads the label at the body tier, at rest and hovered; a
//! theme that CamCraft corrects (`KIT_COLOUR_FIXES`) is corrected there, not
//! at the button. A theme with no correction draws exactly as the kit
//! ships it.
//! Gate map: pins the label contrast of the next-step button per kit theme.
//! Provenance: our own test, specced from the kit's public theme list.

use super::machines_edit::new_blank_paint;
use super::machines_pane::{harness_with_user_dir, open_machines};
use super::*;
use crate::egui_app::theme_files;

#[test]
fn the_new_blank_label_reads_at_the_body_tier_on_every_kit_theme() {
    theme_files::install();
    let mut h = harness_with_user_dir(None);
    h.run();
    open_machines(&mut h);
    assert!(theme_files::kit_themes().len() >= 24, "the kit themes are installed");
    let mut low = Vec::new();
    for k in theme_files::kit_themes() {
        theme_set(&mut h.state_mut().state.session_prefs, &ThemeRef::Named(k.id.clone()));
        h.state_mut().state.machines_pane.kind_filter = Some(0);
        h.run_steps(4);
        assert!(theme::current() == k.tokens, "the frame is painted in the {} theme", k.id);
        let rest = new_blank_paint(&h);
        h.get_by_label("New blank").hover();
        h.run_steps(3);
        let hovered = new_blank_paint(&h);
        h.event(egui::Event::PointerGone); // the next theme starts at rest
        h.run_steps(2);
        for (state, (ink, fill)) in [("rest", rest), ("hover", hovered)] {
            let r = crate::egui_app::contrast::ratio(ink, fill);
            eprintln!("kit theme {} {state}: New blank {r:.2}:1", k.id);
            if r < crate::egui_app::contrast::BODY {
                low.push(format!("{} {state} {r:.2}:1", k.id));
            }
        }
    }
    assert!(low.is_empty(), "kit themes under the body tier: {low:?}");
}

/// A kit theme with no entry in `KIT_COLOUR_FIXES` has the tokens that the
/// kit's own file gives it, unchanged.
#[test]
fn a_kit_theme_with_no_correction_keeps_its_tokens() {
    theme_files::install();
    let mut checked = 0;
    for &(id, text) in solidcraft_look::themes::BUILTIN {
        if ["solarized-light", "solarized-dark"].contains(&id) {
            continue;
        }
        let Some(k) = theme_files::kit_theme(id) else { continue };
        // CamCraft draws its own icons, so the kit's icon table is dropped, as in `read_builtins`.
        let mut value: serde_json::Value = serde_json::from_str(text).expect("theme json");
        if let Some(top) = value.as_object_mut() {
            top.remove("icon_palette");
        }
        let plain = value.to_string();
        let Ok(mut files) = solidcraft_ui_kit::theme_files::read_builtin(&[(id, plain.as_str())]) else { continue };
        let Some(file) = files.pop() else { continue };
        let raw = theme_files::from_kit(&solidcraft_ui_kit::theme_files::resolve(&file), id).expect("raw table");
        assert!(raw == k.tokens, "{id}: the tokens changed without a correction");
        checked += 1;
    }
    assert!(checked >= 10, "most kit themes were compared: {checked}");
}
