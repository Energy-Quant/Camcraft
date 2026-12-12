//! The shading rows of the Settings window's Graphics section (#5534): the
//! two presets (Performance, Quality), the ground shadow and the ambient
//! occlusion. They left the viewport's Display menu: a user sets them once,
//! not per view. The state fields, the presets and the kept `view.json`
//! keys are the ones the menu used (#2834): only the place of the rows
//! moved. The two switches draw through the one wgpu pass that the native
//! window and the browser shell share, so no row is hidden on wasm; the two
//! wireframe modes draw neither, so the switches are disabled there.
//!
//! Provenance: our own rows, moved from our Display menu (#2834); layout
//! after the settings-page practice of issue #5534; our own wording.

use camcraft_app::view::{Antialias, LineWidth};
use egui::Ui;

use super::layout;
use super::settings_rows::{block, row};
use super::settings_window::{
    ADAPTER, ANTIALIAS, BACKEND, LINE_WIDTH, SAMPLES, antialias_refusal, device_of, line_label, samples_line,
};
use crate::display_quality::QualityPreset;
use crate::state::State;

pub(crate) const GROUND_SHADOW: &str = "Ground shadow";
pub(crate) const AMBIENT_OCCLUSION: &str = "Ambient occlusion";
pub(crate) const PRESET: &str = "Preset";

pub(crate) const NOT_IN_WIREFRAME: &str = "The wireframe modes do not draw this. Select a shaded mode.";

/// #2958: the overlay line width and the anti-aliasing. Each pick goes
/// through its `State` method (which also refuses an unoffered count).
pub(crate) fn page(ui: &mut Ui, state: &mut State) {
    let help = "The width of toolpaths, height planes, outlines and axes.";
    row(ui, LINE_WIDTH, Some(help), |ui| {
        layout::prop_row_hint(ui, LINE_WIDTH, help, |ui| {
            for w in LineWidth::ALL.into_iter().rev() {
                if ui.radio(state.line_width == w, line_label(w)).clicked() && state.line_width != w {
                    state.select_line_width(w);
                }
            }
        });
    });
    let help = "Smooths the edges of models and stock. 4x uses the most graphics memory.";
    row(ui, ANTIALIAS, Some(help), |ui| {
        layout::prop_row_hint(ui, ANTIALIAS, help, |ui| {
            for a in Antialias::ALL.into_iter().rev() {
                let why = antialias_refusal(state, a);
                let r = ui.add_enabled(why.is_none(), egui::RadioButton::new(state.antialias == a, a.word()));
                let r = match &why {
                    Some(why) => r.on_disabled_hover_text(why),
                    None => r,
                };
                if r.clicked() && state.antialias != a {
                    state.select_antialias(a);
                }
            }
        });
    });
    rows(ui, state);
    super::settings_moved::origin_names_row(ui, state);
}

/// Restore page defaults on Graphics: a 1.5 pt line width and 4x
/// anti-aliasing (or the highest offered count), the origin names shown,
/// and the Performance preset (ground shadow and ambient occlusion off).
pub(crate) fn defaults(state: &mut State) {
    if QualityPreset::active(state.effects()) != Some(QualityPreset::Performance) {
        QualityPreset::Performance.apply(state);
        state.persist_view();
    }
    if !state.show_gizmo_names {
        state.set_gizmo_names(true);
    }
    if state.line_width != LineWidth::default() {
        state.select_line_width(LineWidth::default());
    }
    let default = Antialias::default();
    let reset_antialias = if state.samples_offered.contains(&default.samples()) {
        Some(default)
    } else {
        Antialias::ALL
            .into_iter()
            .filter(|a| state.samples_offered.contains(&a.samples()))
            .max_by_key(|a| a.samples())
    };
    if let Some(next) = reset_antialias.filter(|&a| a != state.antialias) {
        state.select_antialias(next);
    }
}

/// The graphics device the viewport runs on: read-only.
pub(crate) fn device(ui: &mut Ui, state: &State) {
    let (adapter, backend) = device_of(state.gpu_line.as_deref())
        .unwrap_or_else(|| ("Not known".to_owned(), "Not known".to_owned()));
    block(ui, ADAPTER, None, |ui| named(ADAPTER, ui, &adapter));
    block(ui, BACKEND, None, |ui| named(BACKEND, ui, &backend));
    let help = "The anti-aliasing sample counts that this device offers.";
    block(ui, SAMPLES, Some(help), |ui| named(SAMPLES, ui, &samples_line(&state.samples_offered)));
    layout::hint(ui, "Read-only: the device is chosen when CamCraft starts.");
}

/// A read-only value, named by its row for the accessibility tree.
fn named(label: &str, ui: &mut Ui, value: &str) {
    solidcraft_ui_kit::named_control(ui, label, |ui| solidcraft_ui_kit::value_row(ui, "", value));
}

/// The preset radios and the two shading switches. Each change is kept
/// as the menu kept it (`persist_view`; held while the window is open).
pub(crate) fn rows(ui: &mut Ui, state: &mut State) {
    let mut kept = false;
    let help = "Performance draws fastest. Quality turns on the ground shadow and the ambient occlusion. One switch changed by hand leaves no preset chosen.";
    row(ui, PRESET, Some(help), |ui| {
        layout::prop_row_hint(ui, PRESET, help, |ui| {
            let active = QualityPreset::active(state.effects());
            // The row lays out right to left, so the reversed list reads Performance first.
            for preset in QualityPreset::ALL.into_iter().rev() {
                if ui.radio(active == Some(preset), preset.label()).on_hover_text(preset.tooltip()).clicked() {
                    preset.apply(state);
                    kept = true;
                }
            }
        });
    });
    // The switches keep their values for the next shaded mode.
    let shaded = !state.display.is_wireframe();
    ui.add_enabled_ui(shaded, |ui| {
        // The reason hangs on each row, caption and box: a disabled group's
        // own response is enabled (it is the parent's), so it would never show.
        let help = "Draw a soft shadow of the model on the floor.";
        kept |= row(ui, GROUND_SHADOW, Some(help), |ui| switch_row(ui, GROUND_SHADOW, &mut state.ground_shadow, help));
        let help = "Make the faces of the model darker in their corners.";
        kept |= row(ui, AMBIENT_OCCLUSION, Some(help), |ui| {
            switch_row(ui, AMBIENT_OCCLUSION, &mut state.ambient_occlusion, help)
        });
    });
    if kept {
        state.persist_view();
    }
}

/// One check row. `help` is the hover of the box; a disabled row says
/// `NOT_IN_WIREFRAME` on the box and on its caption. Returns whether the value changed.
fn switch_row(ui: &mut Ui, label: &str, value: &mut bool, help: &str) -> bool {
    let top = ui.cursor().min;
    let r = layout::check_row(ui, label, value).on_hover_text(help).on_disabled_hover_text(NOT_IN_WIREFRAME);
    let caption = egui::Rect::from_min_max(top, egui::pos2(r.rect.left(), r.rect.bottom()));
    if !ui.is_enabled() && caption.is_positive() {
        ui.interact(caption, r.id.with("caption-why"), egui::Sense::hover()).on_disabled_hover_text(NOT_IN_WIREFRAME);
    }
    r.changed()
}
