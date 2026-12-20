//! Milling interaction model using CamCraft's undoable draft and GPUI input.
mod bar;
mod browser;
mod edit;
mod extra;
mod fields;
mod keys;
mod layout;
mod operations;

use super::{Action, Desktop, kit, post::review, ribbon::Page, workspace::button};
use crate::{
    mill::{Command, Job},
    post::{Axes, Pair},
    tooling::{self, Cut},
    types::View,
};
use edit::{Edit, Field};
use gpui::{prelude::*, *};
use keys::cycle;

const EDIT_NOTICE: &str = "Поле открыто. Enter — принять число, Esc — отменить.";

#[derive(Default)]
pub(super) struct Draft {
    pub(super) job: Option<Job>,
    pub(super) stock: super::stock::Inspection,
    pub(super) parked_stock: Option<super::stock::StockView>,
    pub(super) ribbon_page: Page,
    pub(super) saved: Option<crate::mill::Plan>,
    scroll: UniformListScrollHandle,
    ops_scroll: UniformListScrollHandle,
    ops_revealed: std::cell::Cell<Option<(u32, usize)>>,
    pub(super) pending_op: Option<(u32, Command)>,
    tree: std::cell::OnceCell<browser::FaceTree>,
    extra: Option<(Page, Extra)>,
    options_scroll: UniformListScrollHandle,
    cursor: usize,
    edit: Option<Edit>,
    pub(super) error: Option<String>,
}

impl Draft {
    pub(super) fn editing(&self) -> bool {
        self.edit.is_some()
    }

    pub(super) fn dirty(&self) -> bool {
        self.editing()
            || self
                .job
                .as_ref()
                .is_some_and(|job| match self.saved.as_ref() {
                    Some(saved) => job.plan() != saved,
                    None => job.can_undo() || job.can_redo(),
                })
    }

    fn expanded(&self, page: Page) -> Option<Extra> {
        self.extra
            .filter(|&(owner, _)| owner == page)
            .map(|(_, panel)| panel)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Extra {
    Face,
    Details,
    Warnings,
    Options(Choice),
}

#[derive(Clone, Copy, PartialEq)]
enum Choice {
    Tool,
    Holder,
    Material,
    Coolant,
}

#[derive(Clone, Copy)]
enum Cmd {
    Apply(Command),
    Toggle(Extra),
    Assembly,
    Choose(Choice, usize),
    Edit(Field),
    Step(Field, f64),
    Commit,
    Cancel,
}

impl Cmd {
    // Edits stay on the originating task, including the two accessory pages.
    // Keyboard catalog changes reveal the corresponding fields.
    fn page(self, current: Page) -> Page {
        match self {
            Self::Assembly if current == Page::Stock => Page::Tool,
            Self::Apply(Command::Axes(_)) => Page::Home,
            Self::Apply(Command::Profile(_)) => Page::Post,
            Self::Apply(Command::Accessories(_)) if current == Page::Construct => Page::Construct,
            Self::Apply(Command::Accessories(_)) => Page::Fixture,
            Self::Apply(Command::Strategy(_)) => Page::Paths,
            Self::Choose(Choice::Tool | Choice::Holder, _) => Page::Tool,
            Self::Choose(Choice::Material | Choice::Coolant, _) => Page::Cut,
            _ => current,
        }
    }
}

impl Desktop {
    pub(super) fn ribbon_correction(&self) -> Option<Page> {
        if !matches!(self.page, Page::Home | Page::Paths) {
            return None;
        }
        let job = self.draft.job.as_ref()?;
        if job.setup.build
            || (self.page == Page::Paths && job.setup.axes != crate::post::Axes::Three)
        {
            return None;
        }
        layout::correction(job).map(|(target, _)| target)
    }

    pub(super) fn run_edit_notice(&mut self, cx: &mut Context<Self>) {
        self.draft.error = Some(EDIT_NOTICE.into());
        cx.notify();
    }

    pub(super) fn pick(&mut self, position: Point<Pixels>, w: &mut Window, cx: &mut Context<Self>) {
        let (Some(job), Some(bounds), Some(vp)) =
            (&self.draft.job, self.viewport_bounds.get(), self.model_vp)
        else {
            return;
        };
        if self.inspecting_stock()
            || job.assembly_visible()
            || matches!(self.scene.view, View::Machine | View::Table)
            || self.waiting
            || self.loading
            || self.error.is_some()
            || self.shown != Some(self.scene)
            || !bounds.contains(&position)
            || self.pending.is_some()
            || self.wizard.is_some()
            || self.dialog
        {
            return;
        }
        let uv = [
            f32::from(position.x - bounds.origin.x) / f32::from(bounds.size.width),
            f32::from(position.y - bounds.origin.y) / f32::from(bounds.size.height),
        ];
        if uv.iter().all(|v| (0.0..=1.0).contains(v)) {
            let face = job.part.pick(vp, uv);
            self.mill_command(Command::Select(face), w, cx);
        }
    }

    pub(in crate::ui) fn mill_command(
        &mut self,
        command: Command,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_mill(Cmd::Apply(command), w, cx);
    }

    fn run_mill(&mut self, command: Cmd, w: &mut Window, cx: &mut Context<Self>) {
        self.run_mill_mode(command, false, w, cx);
    }

    pub(in crate::ui) fn apply_confirmed_mill(
        &mut self,
        command: Command,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_mill_mode(Cmd::Apply(command), true, w, cx);
    }

    fn run_mill_mode(
        &mut self,
        command: Cmd,
        confirmed: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.pending.is_some() || self.wizard.is_some() || self.dialog {
            return;
        }
        self.draft.pending_op = None;
        if !confirmed
            && let Cmd::Apply(cmd @ (Command::Earlier | Command::Later | Command::Remove)) = command
        {
            if self.draft.edit.is_some() {
                self.draft.error = Some(EDIT_NOTICE.into());
                cx.notify();
                return;
            }
            if let Some((id, possible)) = self.draft.job.as_ref().and_then(|job| {
                let plan = job.plan();
                let active = plan.active;
                let count = plan.operations.len();
                let possible = match cmd {
                    Command::Earlier => active > 0,
                    Command::Later => active + 1 < count,
                    Command::Remove => count > 1,
                    _ => false,
                };
                plan.operations
                    .get(active)
                    .map(|operation| (operation.id, possible))
            }) {
                if !possible {
                    let reason = if matches!(cmd, Command::Remove) {
                        "Нельзя удалить единственную операцию."
                    } else {
                        "Операция уже находится на краю списка."
                    };
                    self.draft.error = Some(reason.into());
                    cx.notify();
                    return;
                }
                self.draft.pending_op = Some((id, cmd));
                self.browser = true;
                w.focus(&self.focus, cx);
                cx.notify();
            }
            return;
        }
        w.focus(&self.focus, cx);
        let dismiss = matches!(command, Cmd::Cancel) && !self.draft.editing();
        if !dismiss && !matches!(command, Cmd::Toggle(Extra::Warnings | Extra::Details)) {
            self.draft.error = None;
        }
        let refresh = self.inspecting_stock()
            && !matches!(command, Cmd::Cancel | Cmd::Toggle(_) | Cmd::Edit(_));
        let preserve_map = refresh
            && matches!(
                command,
                Cmd::Apply(
                    Command::Build
                        | Command::Append
                        | Command::Activate(_)
                        | Command::Earlier
                        | Command::Later
                        | Command::Remove
                        | Command::Undo
                        | Command::Redo
                )
            );
        if refresh {
            if preserve_map {
                self.retain_stock_options();
            } else {
                self.discard_stock();
            }
        }
        match self.execute_mill(command) {
            Err(message) => {
                if preserve_map {
                    self.discard_stock();
                }
                self.draft.error = Some(message);
            }
            Ok(page) if page != self.page => {
                self.draft.extra = None;
                self.select_page(page, w, cx);
            }
            Ok(_) => {
                if matches!(command, Cmd::Apply(Command::Append)) {
                    self.browser = true;
                }
                if refresh {
                    self.refresh_stock(w, cx);
                }
            }
        }
        self.submit();
        cx.notify();
    }

    fn execute_mill(&mut self, command: Cmd) -> Result<Page, String> {
        let loaded = self.hnc_loaded();
        let draft = &mut self.draft;
        let Some(job) = draft.job.as_mut() else {
            return Ok(self.page);
        };
        let cut = job.setup.cut;
        if draft.edit.is_some() && !matches!(command, Cmd::Commit | Cmd::Cancel) {
            return Err(EDIT_NOTICE.into());
        }
        let before = job.assembly_visible();
        let previous = job.setup.profile;
        let old = job.overlay.clone();
        let action = match command {
            Cmd::Cancel => {
                draft.edit = None;
                draft.extra = None;
                draft.pending_op = None;
                return Ok(self.page);
            }
            Cmd::Toggle(panel) => {
                let target = (self.page, panel);
                draft.extra = (draft.extra != Some(target)).then_some(target);
                if draft.extra.is_none() {
                    return Ok(self.page);
                }
                if let Extra::Options(which) = panel {
                    draft.cursor = which.selected_row(cut);
                    draft
                        .options_scroll
                        .scroll_to_item(draft.cursor, ScrollStrategy::Nearest);
                }
                if panel != Extra::Face {
                    return Ok(self.page);
                }
                self.browser = true;
                if !before {
                    return Ok(self.page);
                }
                // Selecting the geometry task leaves the isolated assembly.
                None
            }
            Cmd::Assembly => None,
            Cmd::Edit(field) => {
                draft.extra = None;
                draft.edit = Some(Edit::new(field, cut));
                return Ok(self.page);
            }
            Cmd::Commit => {
                let Some(edit) = &draft.edit else {
                    return Ok(self.page);
                };
                Some(Command::Cut(edit.commit(cut)?))
            }
            Cmd::Step(field, sign) => Some(Command::Cut(field.step(cut, sign)?)),
            Cmd::Choose(which, index) => Some(Command::Cut(which.change(cut, index)?)),
            Cmd::Apply(cmd) => Some(cmd),
        };
        if let Some(cmd) = action {
            job.apply(cmd)?;
        } else {
            job.show_assembly(!before)?;
        }
        let enter = review::entering(previous, job, action);
        let face = matches!(action, Some(Command::Select(_)));
        if enter || face {
            job.show_assembly(false)?;
        }
        if let Some(ix) = job.setup.face
            && matches!(
                action,
                Some(
                    Command::Select(_)
                        | Command::Undo
                        | Command::Redo
                        | Command::Append
                        | Command::Activate(_)
                        | Command::Earlier
                        | Command::Later
                        | Command::Remove
                )
            )
            && let Some(tree) = draft.tree.get()
        {
            tree.reveal(ix, &draft.scroll);
        }
        if matches!(draft.extra, Some((_, Extra::Options(_))))
            || (job.assembly_visible() && matches!(draft.extra, Some((_, Extra::Face))))
        {
            draft.extra = None;
        }
        draft.edit = None;
        let changed = match (&old, &job.overlay) {
            (Some(a), Some(b)) => !std::sync::Arc::ptr_eq(a, b),
            (None, None) => false,
            _ => true,
        };
        let reset = before != job.assembly_visible()
            || (previous.pair == Pair::HncReview && job.setup.profile.pair != previous.pair)
            || (face && review::machine_view(self.scene.view));
        let refit = review::sync(&mut self.scene, job, loaded, enter, reset);
        if refit {
            self.fit();
        }
        if changed || refit {
            self.click_start = None;
            self.scene.overlay_revision = self.scene.overlay_revision.saturating_add(1);
        }
        let page = command.page(self.page);
        Ok(if enter { Page::Post } else { page })
    }
}

impl Choice {
    fn change(self, mut cut: Cut, index: usize) -> Result<Cut, String> {
        if index >= self.info(cut).2 {
            return Err("Нет такого варианта в каталоге.".into());
        }
        match self {
            Self::Tool if index != cut.tool => return tooling::preset(index, cut.material),
            Self::Material if index != cut.material => {
                let preset = tooling::preset(cut.tool, index)?;
                cut.material = index;
                cut.vc = preset.vc;
                cut.fz = preset.fz;
            }
            Self::Holder if tooling::fits(cut.tool, index) => cut.holder = index,
            Self::Holder => return Err("Патрон не подходит к хвостовику.".into()),
            Self::Coolant => cut.coolant = index,
            _ => {}
        }
        Ok(cut)
    }
}

#[cfg(test)]
mod tests;
