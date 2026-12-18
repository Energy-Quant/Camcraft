//! #7549: the Navigation page of the Settings window: the mouse mapping of
//! the 3D view (`nav_presets`), with SolidCraft's list and ids, so a person
//! who uses both apps picks the same one in each. The choice is a per-user
//! preference (`mouse_mapping` in `prefs.json`), never a document command;
//! OK / Cancel / Apply hold it like every other setting (#5957).
//!
//! Provenance: our own page; the list is SolidCraft's (`nav_presets`).

use egui::Ui;

use super::layout;
use super::nav_presets::{self, NAV_PRESETS};
use super::settings_rows::row;
use crate::state::State;

/// The row's name (and what the search finds it by).
pub(crate) const MOUSE_MAPPING: &str = "Mouse mapping";
/// The width of the dropdown, at least (it grows to its longest row).
const DROP_W: f32 = 220.0;

/// The page as the Settings window draws it (a kit settings page).
pub(crate) fn page(ui: &mut Ui, state: &mut State) {
    solidcraft_ui_kit::settings_page(ui, |ui| draw(ui, state));
}

/// Restore page defaults: the default mapping.
pub(crate) fn defaults(state: &mut State) {
    set(state, None);
}

/// Draw the page.
fn draw(ui: &mut Ui, state: &mut State) {
    let current = super::nav_input::preset_of(state);
    let help = "What the mouse buttons do in the 3D view. The same list as SolidCraft's.";
    let mut pick = current.id;
    row(ui, MOUSE_MAPPING, Some(help), |ui| {
        layout::prop_row_hint(ui, MOUSE_MAPPING, help, |ui| {
            let rows: Vec<(&'static str, String, Option<&str>)> =
                NAV_PRESETS.iter().map(|p| (p.id, p.label.to_owned(), Some(p.help))).collect();
            let r = layout::kit_choice(ui, "settings-mouse-mapping", &mut pick, &rows, DROP_W);
            layout::name_by_row(ui, r);
        });
    });
    ui.label(current.help);
    if pick != current.id {
        set(state, Some(pick));
    }
}

/// Keep the choice. `None` is the default mapping (Restore page defaults).
pub(crate) fn set(state: &mut State, id: Option<&str>) {
    state.mouse_mapping = id.filter(|id| nav_presets::preset(Some(id)).id == *id).map(str::to_owned);
    state.persist_prefs();
}
