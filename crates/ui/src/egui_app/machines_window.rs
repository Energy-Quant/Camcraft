//! #6570: the Machines window. Machine selection and setup are not a tab
//! of Properties: a non-modal in-app window, like the tool library, holds
//! the machine of one setup (the own / document choice, the library pick,
//! the overview, Load / Edit / Clear, the rotary and trunnion sections)
//! beside the machine catalogue (browse, filter, validate, "Use for this
//! setup"). Every change is the command that the Properties page queued
//! before; the window itself is view state, never saved, never undoable.
//! The Browser's Machine node, the Browser's View menu, the Issues card and
//! the gate route open it through `actions::target` / `open_machines_window`.
//! Provenance: our own window over the kit `Window` glue (`kit_window`);
//! no HSMWorks material involved.

use egui::Id;

use crate::state::{SetupPage, State, UiTarget};

/// The window's title.
pub(crate) const TITLE: &str = "Machines";
/// The window's width in points (two columns: the setup's machine, the catalogue).
const WIDTH: f32 = 860.0;
/// The one line that Properties keeps where the machine page was.
pub(crate) const IN_WINDOW: &str = "The machine of a setup is chosen in the Machines window.";

impl State {
    /// Open the Machines window for setup `name` (`""` - the implicit
    /// context). A second call retargets the open window.
    pub(crate) fn open_machines_window(&mut self, name: &str) {
        self.machines_pane.window = Some(name.to_owned());
    }

    /// The door of `actions::target`: a setup's Machine node opens the window
    /// for that setup (and nothing else changes). `false` for each other target.
    pub(crate) fn machine_node_opens_window(&mut self, t: &UiTarget) -> bool {
        let UiTarget::SetupNode(name, SetupPage::Machine) = t else { return false };
        self.open_machines_window(name);
        true
    }
}

/// Draw the window when it is open. The title row's close, or Escape while
/// it is the top window, closes it; nothing is queued then.
pub(crate) fn window(ctx: &egui::Context, state: &mut State) {
    let Some(setup) = state.machines_pane.window.clone() else { return };
    let ctx_name = (!setup.is_empty()).then_some(setup.as_str());
    let title = ctx_name.map_or_else(|| TITLE.to_owned(), |n| format!("{TITLE} - {n}"));
    let closed = super::kit_window::closable(ctx, Id::unique("machines-window"), ("settings", &title), WIDTH, |ui| {
        let pal = super::theme::current();
        ui.columns(2, |cols| {
            egui::ScrollArea::vertical().id_salt("machines_window_setup").show(&mut cols[0], |ui| {
                super::setup_pages::machine_body(ui, state, ctx_name);
            });
            super::machines_pane::draw(&mut cols[1], state, &pal);
        });
    });
    if closed {
        state.machines_pane.window = None;
    }
}
