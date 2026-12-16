//! #6571: the Post process window. Post selection and setup are not a tab
//! of Properties: a non-modal in-app window, like the Machines window,
//! holds the post of one setup (the own / document choice, the post
//! picker, the output and program options, the post's own options). Every
//! change is the command that the Properties page queued before; the
//! window itself is view state, never saved, never undoable. The
//! Browser's Post node, the Browser's View menu and the Issues card open it
//! through `actions::target` / `open_post_window`.
//! Provenance: our own window over the kit `Window` glue (`kit_window`);
//! no HSMWorks material involved.

use egui::Id;

use crate::state::{SetupPage, State, UiTarget};

/// The window's title.
pub(crate) const TITLE: &str = "Post process";
/// The window's width in points.
const WIDTH: f32 = 520.0;
/// The one line that Properties keeps where the post page was.
pub(crate) const IN_WINDOW: &str = "The post of a setup is chosen in the Post process window.";

impl State {
    /// Open the Post process window for setup `name` (`""` - the implicit
    /// context). A second call retargets the open window.
    pub(crate) fn open_post_window(&mut self, name: &str) {
        self.post_window = Some(name.to_owned());
    }

    /// The door of `actions::target`: a setup's Post node opens the window
    /// for that setup (and nothing else changes). `false` for each other target.
    pub(crate) fn post_node_opens_window(&mut self, t: &UiTarget) -> bool {
        let UiTarget::SetupNode(name, SetupPage::Post) = t else { return false };
        self.open_post_window(name);
        true
    }
}

/// Draw the window when it is open. The title row's close, or Escape while
/// it is the top window, closes it; nothing is queued then.
pub(crate) fn window(ctx: &egui::Context, state: &mut State) {
    let Some(setup) = state.post_window.clone() else { return };
    let ctx_name = (!setup.is_empty()).then_some(setup.as_str());
    let title = ctx_name.map_or_else(|| TITLE.to_owned(), |n| format!("{TITLE} - {n}"));
    let closed = super::kit_window::closable(ctx, Id::unique("post-process-window"), ("settings", &title), WIDTH, |ui| {
        egui::ScrollArea::vertical().id_salt("post_process_window").show(ui, |ui| {
            // #3390: keep the gap that the scroll bar needs on the right.
            super::layout::keep_scroll_gutter(ui, 120.0);
            super::setup_pages::post_body(ui, state, ctx_name);
        });
    });
    if closed {
        state.post_window = None;
    }
}
