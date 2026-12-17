//! #6570: the Library page of the Machines window: search and source filter,
//! the machines in a kit table grouped by kind, and the selected machine's
//! detail card (or the machine file editor). The dock's Machines tab draws
//! the same page until it retires. Every document change is a command that
//! the old catalogue queued: "Use for <setup>" and a double click queue
//! `UseCatalogueMachine`, the setup list `ActivateSetup`, "Load other..."
//! `LoadMachineDialog`. New, Duplicate and Edit open a machine FILE draft.
//! Provenance: our own page over the SolidCraft kit's public controls; no
//! HSMWorks material involved.

use std::borrow::Cow;
use std::sync::Arc;

use egui::{Align, Rect, RichText, ScrollArea, Ui};
use solidcraft_theme::Tokens;
use solidcraft_ui_kit::{CardSurface, Column, StatusTone, Table, Text, catalog_footer, icon_label_button, scope, status_line, text};

use camcraft_app::machine::draft::MachineDraft;
use camcraft_app::machine::library::{self, MachineEntry, MachineSource};
use camcraft_app::setup;

use super::detail;
use super::rows::{self, AXES, GROUPS, NAME, POST, Row, SOURCES, STATE, UNITS, View};
use crate::egui_app::colorvision::text_inks;
use crate::egui_app::layout::{button, button_enabled, kit_menu};
use crate::egui_app::library_view::{self, Head};
use crate::egui_app::machine_file_editor::{self as file_editor, MachineFileEditor};
use crate::egui_app::machines_pane::{CANNOT_ASSIGN, KINDS, MachinesPane, OPEN_FAILED, USE_FOR_SETUP};
use crate::shortcut_keys::chord;
use crate::state::{CommandKind, State};

/// The search box's hint, and its accessible name.
pub(crate) const SEARCH: &str = "Search machines";
/// The accessible name of the list of setups.
pub(crate) const USE_FOR: &str = "Use for";
/// The primary action's hover words with no machine picked.
pub(crate) const PICK_FIRST: &str = "Select a machine first";
/// The label of the action that opens the selected machine file.
pub(crate) const EDIT: &str = "Edit machine";
/// A refused machine's row stands back.
const REFUSED_OPACITY: f32 = 0.55;

/// The selected catalogue entry.
fn selected(p: &MachinesPane) -> Option<&MachineEntry> {
    p.selected.and_then(|i| p.list.as_ref()?.get(i))
}

/// What the primary action says, and why it cannot run, if it cannot.
#[derive(Default)]
pub(crate) struct Gate {
    pub label: String,
    why: Option<Cow<'static, str>>,
}

impl Gate {
    pub(crate) fn ready(&self) -> bool {
        self.why.is_none()
    }

    /// The hover words of the action.
    pub(crate) fn hint(&self) -> String {
        match &self.why {
            Some(why) => why.to_string(),
            None => format!("Make this the setup's machine ({} undoes it)", chord("Z")),
        }
    }
}

/// The primary action now: it runs when a machine is selected and
/// `assign_block` gives no reason.
pub(crate) fn gate(state: &State) -> Gate {
    let label = setup::active(&state.world).map_or_else(|| USE_FOR_SETUP.to_owned(), |s| format!("{USE_FOR} {s}"));
    let why = match selected(&state.machines_pane) {
        Some(e) => blocked(e, state),
        None => Some(Cow::Borrowed(PICK_FIRST)),
    };
    Gate { label, why }
}

/// Why `e` cannot be assigned, in the window's words. A refused machine says
/// only that (#6300): its refusals are rows of the Issues card. "Already the
/// setup's machine" is a state, not a refusal, and stays in words.
fn blocked(e: &MachineEntry, state: &State) -> Option<Cow<'static, str>> {
    let why = e.assign_block(&state.world)?;
    Some(if e.is_valid() { Cow::Owned(format!("Cannot assign: {why}")) } else { Cow::Borrowed(CANNOT_ASSIGN) })
}

/// The primary action: the machine that is selected now, judged now.
pub(crate) fn assign(state: &mut State) {
    let pick = selected(&state.machines_pane).filter(|e| e.assign_block(&state.world).is_none()).map(|e| e.source.clone());
    if let Some(source) = pick {
        state.pending.push_back(CommandKind::UseCatalogueMachine(source));
    }
}

/// The page comes to the front: it shows the selected machine's row, and the
/// machine in use is the selection when there is none.
pub(super) fn show(state: &mut State) {
    crate::egui_app::machines_pane::refresh(state);
    let p = &mut state.machines_pane;
    if p.selected.is_none() {
        p.selected = p.list.as_ref().and_then(|l| l.iter().position(|e| e.source.mount_path() == p.used.mounted));
    }
    p.reveal = p.selected;
    if let Some(slot) = selected(p).map(|e| rows::slot_of(e.kind)) {
        p.browse.set_open(slot, true);
    }
}

/// Draw the page in the room that `ui` has left, less `foot` points. `host`
/// salts its ids: the window and the dock tab each draw a page of their own.
pub(crate) fn page(ui: &mut Ui, state: &mut State, host: &str, foot: f32) {
    let _s = crate::frame_cost::span("ui/machines.library");
    crate::egui_app::icons::ensure_kit_icons();
    super::super::machines_pane::refresh(state);
    let mut refresh = false;
    let mut browse = std::mem::take(&mut state.machines_pane.browse);
    scope(ui, |ui| {
        library_view::header(ui, host, SEARCH, &SOURCES, &mut browse, |ui| refresh = setup_and_refresh(ui, state, host));
        if state.machines_pane.open_error.is_some() {
            status_line(ui, OPEN_FAILED, StatusTone::Error);
        }
        // "Use for" and a double click write the ACTIVE setup's machine, and
        // the window can name another setup: say so, as "This setup" does.
        if let Some(name) = other_setup(state) {
            super::super::setup_pages::not_active_warning(ui, &name);
        }
    });
    state.machines_pane.browse = browse;
    let top = ui.cursor().top() + Tokens::get().space_4;
    let room = ui.available_rect_before_wrap();
    let parts = library_view::split(ui, Rect::from_min_max(egui::pos2(room.left(), top), egui::pos2(room.right(), (room.bottom() - foot).max(top))));
    let view = rows::view(state);
    drop_hidden(state, &view);
    library_view::place(ui, "machines-list", parts.list, |ui| scope(ui, |ui| list(ui, state, host, &view, &parts)));
    library_view::place(ui, "machines-count", parts.count, |ui| scope(ui, |ui| catalog_footer(ui, &view.count)));
    if state.machines_pane.editor.is_some() {
        library_view::place(ui, "machines-editor", parts.detail, |ui| editor(ui, state, host));
    } else {
        library_view::place(ui, "machines-detail", parts.detail, |ui| scope(ui, |ui| card(ui, state, &view)));
    }
    if refresh {
        // #2380: read the shipped folders again, then the catalogue.
        camcraft_app::posting::rescan();
        state.machines_pane.list = None;
    }
}

/// The setup that the window names when it is not the active one.
fn other_setup(state: &State) -> Option<String> {
    let name = state.machines_pane.window.as_deref().filter(|n| !n.is_empty())?;
    (setup::active(&state.world).as_deref() != Some(name)).then(|| name.to_owned())
}

/// A selection that no row shows is dropped (the search, the source filter
/// or a closed group hides it), so no hidden machine stays the target of
/// Edit, Duplicate or "Use for".
fn drop_hidden(state: &mut State, view: &View) {
    let p = &mut state.machines_pane;
    if let Some(i) = p.selected
        && !view.row(i).is_some_and(|(slot, _)| p.browse.is_open(slot, view.first))
    {
        p.selected = None;
    }
}

/// Refresh, and the setup that "Use for" writes: the active one. A pick in
/// the list activates that setup, as the window's other page does. Drawn
/// right to left. Returns whether Refresh was clicked.
fn setup_and_refresh(ui: &mut Ui, state: &mut State, host: &str) -> bool {
    let clicked = icon_label_button(ui, "Refresh", "refresh", true, false).on_hover_text("Read the machine files again").clicked();
    if let Some(active) = setup::active(&state.world) {
        let mut pick = None;
        let r = kit_menu(ui, (host, "use-for"), &active, 150.0, |ui| {
            for name in setup::names(&state.world) {
                if ui.selectable_label(name == active, &name).clicked() && name != active {
                    pick = Some(name);
                }
            }
        });
        crate::egui_app::fields::named(r, USE_FOR);
        text(ui, USE_FOR, Text::Inline);
        if let Some(name) = pick {
            if state.machines_pane.window.is_some() {
                state.machines_pane.window = Some(name.clone());
            }
            state.pending.push_back(CommandKind::ActivateSetup(Some(name)));
        }
    }
    clicked
}

/// What the user did to a row this frame.
#[derive(Default)]
struct Hit {
    chose: Option<usize>,
    assign: Option<usize>,
}

fn list(ui: &mut Ui, state: &mut State, host: &str, view: &View, parts: &library_view::Split) {
    let head = |number: usize, label: &'static str, column: Column<'static>| Head { number, label, column };
    let name = head(NAME, "Name", Column::new("Name", 1.5).flex().min_content_width(130.0));
    let axes = head(AXES, "Axes", Column::new("Axes", 0.0).min_content_width(58.0));
    let status = head(STATE, "State", Column::new("State", 0.0).min_content_width(78.0));
    // A narrow dock pane has room for the name and the state. The detail
    // card below states the axes.
    let heads = if parts.wide {
        let units = head(UNITS, "Units", Column::new("Units", 0.0).min_content_width(56.0));
        vec![name, axes, units, head(POST, "Post", Column::new("Post", 1.0).flex().min_content_width(110.0)), status]
    } else {
        vec![name, status]
    };
    let shown: &[usize] = if parts.wide { &[NAME, AXES, UNITS, POST, STATE] } else { &[NAME, STATE] };
    let p = &mut state.machines_pane;
    let (selected, reveal) = (p.selected, p.reveal.take());
    let mut order = p.browse.order;
    let browse = &mut p.browse;
    let mut hit = Hit::default();
    let empty = (!view.groups.is_empty(), "No machine matches.");
    library_view::table(ui, (host, parts.list), heads, &mut order, empty, |ui, table| {
        for g in &view.groups {
            let mut open = browse.is_open(g.slot, view.first);
            let label = GROUPS.get(g.slot).map_or("", |(_, l)| *l);
            if table.group(ui, label, label, g.rows.len(), &mut open).changed() {
                browse.set_open(g.slot, open);
            }
            if !open {
                continue;
            }
            for r in &g.rows {
                // Two files can state one name: the index keeps their ids apart.
                let response = ui.push_id(r.index, |ui| row(ui, table, r, shown, selected == Some(r.index), &mut hit)).inner;
                if reveal == Some(r.index) {
                    ui.scroll_to_rect(response.rect, Some(Align::Center));
                }
            }
        }
    });
    p.browse.order = order;
    if let Some(i) = hit.chose {
        p.selected = Some(i);
        p.open_error = None;
        if let Some((slot, _)) = view.row(i) {
            p.browse.set_open(slot, true);
        }
    }
    let assign = hit.assign.and_then(|i| p.list.as_ref()?.get(i)).filter(|e| e.assign_block(&state.world).is_none()).map(|e| e.source.clone());
    if let Some(source) = assign {
        state.pending.push_back(CommandKind::UseCatalogueMachine(source));
    }
}

/// One machine. The row is one Tab stop: the kit's `Text::Cell` would be one
/// more for each cell, so a cell is the kit's inline text, and the row alone
/// takes the pointer and the keyboard.
fn row(ui: &mut Ui, table: &mut Table<'_>, r: &Row, shown: &[usize], selected: bool, hit: &mut Hit) -> egui::Response {
    let response = table.row(ui, &r.key, selected, |row| {
        for &column in shown {
            let words = r.cells.get(column).map_or("", String::as_str);
            row.cell(|ui| {
                ui.style_mut().interaction.selectable_labels = false;
                if r.refused && column != STATE {
                    ui.multiply_opacity(REFUSED_OPACITY);
                }
                let cell = text(ui, words, Text::Inline);
                if column == NAME {
                    cell.on_hover_text(&r.from);
                }
            });
        }
    });
    if response.clicked() {
        hit.chose = Some(r.index);
    }
    if response.double_clicked() {
        hit.assign = Some(r.index);
    }
    response
}

/// The detail card: the selected machine, read after the list took its click.
fn card(ui: &mut Ui, state: &State, view: &View) {
    let t = Tokens::get();
    let room = ui.available_size();
    let pad = t.space_16;
    CardSurface(t).frame().inner_margin(pad).show(ui, |ui| {
        let inner = (room - egui::Vec2::splat(2.0 * pad + 2.0)).max(egui::Vec2::ZERO);
        ui.set_min_size(inner);
        ui.set_max_size(inner);
        ScrollArea::vertical().id_salt("machines-detail").max_height(inner.y).auto_shrink([false, false]).show(ui, |ui| {
            let p = &state.machines_pane;
            match selected(p).zip(p.selected.and_then(|i| view.row(i))) {
                Some((e, (_, row))) => {
                    detail::draw(ui, e, row, blocked(e, state).as_deref());
                }
                None => {
                    text(ui, detail::NOTHING, Text::Note("machines-nothing"));
                }
            }
        });
    });
}

/// The machine file editor (#383), in the detail's place.
fn editor(ui: &mut Ui, state: &mut State, host: &str) {
    let inks = text_inks(ui, &state.session_prefs);
    let pal = crate::egui_app::theme::current();
    // The detail card is away: the reason that shuts "Use for" stays in view,
    // with the name, for the draft is a different machine.
    if let Some(why) = selected(&state.machines_pane).and_then(|e| Some(format!("{} - {}", e.name, blocked(e, state)?))) {
        scope(ui, |ui| status_line(ui, &why, StatusTone::Dim));
    }
    let p = &mut state.machines_pane;
    let dir = p.user_dir.clone().flatten();
    let Some(ed) = p.editor.as_mut() else { return };
    // Full width like the list: shrunk to its content, the editor kept last
    // frame's width and clipped the axis chain's rows.
    let out = ScrollArea::vertical()
        .id_salt((host, "editor"))
        .auto_shrink([false, true])
        .show(ui, |ui| file_editor::draw(ui, ed, dir.as_deref(), &pal, inks.error))
        .inner;
    if out.close {
        p.editor = None;
    }
    if let Some(saved) = out.saved {
        // Re-read the catalogue, then select and show the file just written.
        let list = Arc::new(library::enumerate_with(&state.world, dir.as_deref()));
        let at = list.iter().position(|e| matches!(&e.source, MachineSource::File(f) if *f == saved));
        let p = &mut state.machines_pane;
        p.set_list(list);
        p.selected = at;
        p.reveal = at;
        if at.is_some() {
            p.browse.show_all();
        }
        let view = rows::view(state);
        if let Some((slot, _)) = at.and_then(|i| view.row(i)) {
            state.machines_pane.browse.set_open(slot, true);
        }
    }
}

/// The library's file actions, at the left of the footer: New..., Duplicate,
/// Edit and Load other.... The three that open a draft wait while a machine
/// file is open in the editor.
pub(crate) fn file_actions(ui: &mut Ui, state: &mut State, host: &str) {
    let free = state.machines_pane.editor.is_none();
    let mut open: Option<Result<MachineDraft, String>> = None;
    ui.add_enabled_ui(free, |ui| {
        let r = kit_menu(ui, (host, "new"), "New...", 0.0, |ui| {
            for kind in KINDS {
                let label = GROUPS.iter().find(|(k, _)| *k == Some(kind)).map_or("", |(_, l)| *l);
                if ui.selectable_label(false, label).clicked() {
                    open = Some(Ok(MachineDraft::blank(kind)));
                }
            }
        });
        r.on_hover_text("A new machine file with the keys its kind requires");
    });
    let source = selected(&state.machines_pane).map(|e| e.source.clone());
    let ready = free && source.is_some();
    if button_enabled(ui, ready, "Duplicate")
        .on_hover_text("A new machine file copied from the selected machine")
        .on_disabled_hover_text("Select a machine to copy")
        .clicked()
        && let Some(src) = &source
    {
        open = Some(MachineDraft::from_template(src).map_err(|r| r.to_string()));
    }
    if button_enabled(ui, ready, EDIT)
        .on_hover_text("Edit the selected machine file (a shipped one saves as a copy)")
        .on_disabled_hover_text("Select a machine to edit")
        .clicked()
        && let Some(src) = &source
    {
        open = Some(MachineDraft::open(src).map_err(|r| r.to_string()));
    }
    let load = match state.browser_refusal_of(&CommandKind::LoadMachineDialog) {
        None => button(ui, "Load other...").on_hover_text("Load a machine file (.mch) for the active setup").clicked(),
        Some(why) => button_enabled(ui, false, RichText::new("Load other...")).on_disabled_hover_text(why).clicked(),
    };
    if load {
        state.pending.push_back(CommandKind::LoadMachineDialog);
    }
    let p = &mut state.machines_pane;
    match open {
        Some(Ok(draft)) => {
            p.open_error = None;
            p.editor = Some(MachineFileEditor::new(draft));
        }
        Some(Err(why)) => p.open_error = Some((source.map_or_else(String::new, |s| s.label()), why)),
        None => {}
    }
}
