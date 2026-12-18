//! #7549: the Navigation page. A mouse mapping picked in the list works at
//! once, waits for Apply or OK before the per-user file takes it, and
//! "Restore page defaults" goes back to the default mapping. An id that this
//! build does not know is the default, and the start status names it.
//! Gate map: covers ui::egui_app::settings_navigation, ui::egui_app::settings_window.
//! Provenance: our own tests over our own page; no vendor material.

use super::snapshot::pick;
use super::*;
use crate::egui_app::nav_presets::{self, DEFAULT_PRESET};
use crate::egui_app::settings_navigation::MOUSE_MAPPING;

fn label(id: &str) -> &'static str {
    nav_presets::preset(Some(id)).label
}

#[test]
fn a_mapping_is_kept_on_apply_and_the_reset_brings_the_default_back() {
    let dir = temp_dir("mapping");
    let file = dir.join(prefs::FILE_NAME);
    let mut h = open_on(&dir, Section::Navigation);
    assert_eq!(combo_value(&h, MOUSE_MAPPING).as_deref(), Some(label(DEFAULT_PRESET)), "the default shows first");
    pick(&mut h, MOUSE_MAPPING, label("blender"));
    assert_eq!(combo_value(&h, MOUSE_MAPPING).as_deref(), Some(label("blender")));
    assert_eq!(h.state().state.mouse_mapping.as_deref(), Some("blender"), "in force at once");
    assert_eq!(prefs::load(&file).0.mouse_mapping, None, "held until Apply or OK");
    apply(&mut h);
    assert_eq!(prefs::load(&file).0.mouse_mapping.as_deref(), Some("blender"), "Apply writes it");
    press(&mut h, settings::RESET);
    assert_eq!(h.state().state.mouse_mapping, None, "the reset is the default mapping");
    press(&mut h, settings::OK);
    assert_eq!(prefs::load(&file).0.mouse_mapping, None, "the reset is kept");
    assert!(h.state().state.pending.is_empty(), "a setting, never a command");
}

#[test]
fn an_unknown_mapping_in_the_file_is_the_default_and_is_named() {
    let dir = temp_dir("mapping-unknown");
    let file = dir.join(prefs::FILE_NAME);
    std::fs::write(&file, r#"{"format":"camcraft-prefs/1","mouseMapping":"no-such-mapping"}"#).expect("write prefs");
    let mut h = shell_harness();
    h.state_mut().state.load_prefs_from(file);
    let st = &h.state().state;
    assert_eq!(st.mouse_mapping, None);
    assert!(st.status.contains("no-such-mapping"), "the status names it: {}", st.status);
}

/// Opt-in: writes PNGs only when `CAMCRAFT_7549_SHOTS_OUT` names a folder.
#[test]
#[ignore = "evidence generator: opt-in with CAMCRAFT_7549_SHOTS_OUT"]
fn render_mouse_mapping_evidence_7549() {
    let _gpu = crate::headless_gpu::gpu_guard();
    let Some(out) = std::env::var_os("CAMCRAFT_7549_SHOTS_OUT").map(PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&out);
    let dir = temp_dir("mapping-shots");
    let mut h = open_on(&dir, Section::Navigation);
    h.render().expect("render").save(out.join("after-navigation-page.png")).expect("save image");
    h.get_by_role_and_label(Role::ComboBox, MOUSE_MAPPING).click();
    h.run_steps(2);
    h.render().expect("render").save(out.join("after-mapping-list.png")).expect("save image");
    h.get_by_label(label("fusion")).click();
    h.run_steps(3);
    h.render().expect("render").save(out.join("after-fusion-picked.png")).expect("save image");
}
