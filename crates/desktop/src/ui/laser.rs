//! Offline Photon workspace from CamCraft design notes and the GPUI view API.
mod bed;
mod controls;
mod edit;
mod files;
mod home;
mod options;
mod panels;
mod plot;
mod status;

use super::kit::{
    self, BAD, BLUE, FIELD, HEAD, HOVER, INPUT, Icon, LINE, MUTED, OK, PANEL, RAISED, SELECTED,
    SOFT, TEXT, WARN, col, row, rule, small, strong,
};
use super::ribbon::Page;
use crate::laser::{Action as Change, Job, Primitive, Target};
use controls::*;
use edit::{Edit, Field};
use gpui::{prelude::*, *};
use photon_cam::{Mode, Operation};
use std::path::PathBuf;

#[derive(Clone, Copy)]
enum Cmd {
    Open,
    Save,
    Demo,
    Replace,
    Cancel,
    Help,
    Browser,
    Page(Page),
    Issue(usize),
    Apply(Change),
    Toggle(u64),
    Step(Field, f64),
    Edit(Field),
    Commit,
    Fit,
    Zoom(f64),
    Travels,
}

pub(super) struct LaserPane {
    focus: FocusHandle,
    keep: FocusHandle,
    discard: FocusHandle,
    job: Option<Job>,
    pending: Option<Option<PathBuf>>,
    busy: Option<&'static str>,
    notice: Option<(String, u32)>,
    issue: usize,
    edit: Option<Edit>,
    help: bool,
    browser: bool,
    page: Page,
    travels: bool,
    view: bed::View,
    list: UniformListScrollHandle,
}

impl LaserPane {
    fn empty(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            keep: cx.focus_handle(),
            discard: cx.focus_handle(),
            job: None,
            pending: None,
            busy: None,
            notice: None,
            issue: 0,
            edit: None,
            help: false,
            browser: true,
            page: Page::Home,
            travels: false,
            view: bed::View::default(),
            list: UniformListScrollHandle::new(),
        }
    }

    pub(super) fn new(path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut pane = Self::empty(cx);
        pane.activate(window, cx);
        pane.load(path, window, cx);
        pane
    }

    pub(in crate::ui) fn blank(name: String, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut pane = Self::empty(cx);
        pane.new_project(name, w, cx);
        pane
    }

    // Desktop has already asked about replacing a dirty document. Do not
    // discard the current job (or any unfinished input) if creation fails.
    pub(in crate::ui) fn new_project(
        &mut self,
        name: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy.is_some() || self.pending.is_some() {
            self.notice = Some(("Сначала завершите работу с файлом Photon.".into(), BAD));
        } else {
            self.install(Job::blank(name));
        }
        self.activate(w, cx);
        cx.notify();
    }

    pub(in crate::ui) fn set_page(&mut self, page: Page, w: &mut Window, cx: &mut Context<Self>) {
        if self.can_edit() {
            self.page = match page {
                Page::Cut | Page::Post | Page::Mcp => page,
                _ => Page::Home,
            };
            self.notice = None;
        } else if self.edit.is_some() && page != self.page {
            self.notice = Some((
                "Завершите ввод: Enter — принять, Esc — отменить.".into(),
                BAD,
            ));
        }
        self.activate(w, cx);
        cx.notify();
    }

    pub(in crate::ui) fn current_page(&self) -> Page {
        self.page
    }

    pub(in crate::ui) fn history(&mut self, redo: bool, w: &mut Window, cx: &mut Context<Self>) {
        let action = if redo { Change::Redo } else { Change::Undo };
        self.act(Cmd::Apply(action), w, cx);
    }

    pub(in crate::ui) fn save_dialog(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.act(Cmd::Save, w, cx);
    }

    pub(super) fn document_title(&self) -> String {
        if let Some(busy) = self.busy {
            return busy.to_owned();
        }
        let Some(job) = &self.job else {
            return "Нет проекта".into();
        };
        let name = job.doc().name.trim();
        let name = if name.is_empty() {
            "Без названия"
        } else {
            name
        };
        name.to_owned()
    }

    pub(super) fn dirty(&self) -> bool {
        self.edit.is_some() || self.job.as_ref().is_some_and(Job::dirty)
    }

    pub(super) fn is_busy(&self) -> bool {
        self.busy.is_some()
    }

    pub(super) fn help_open(&self) -> bool {
        self.help
    }

    pub(super) fn toggle_help(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.act(Cmd::Help, w, cx);
    }

    pub(super) fn activate(&self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = if self.pending.is_some() {
            &self.keep
        } else {
            &self.focus
        };
        window.focus(focus, cx);
    }

    fn selected(&self) -> Option<&Operation> {
        self.job.as_ref()?.operation()
    }

    fn reveal(&self) {
        if let Some(job) = &self.job
            && let Some(i) = job
                .doc()
                .operations
                .iter()
                .position(|op| Some(op.id) == job.selected)
        {
            self.list.scroll_to_item(i, ScrollStrategy::Center);
        }
    }

    fn change(&mut self, action: Change) -> Result<(), String> {
        let job = self
            .job
            .as_mut()
            .ok_or("Создайте или откройте проект Photon")?;
        match action {
            Change::Undo if !job.can_undo() => return Err("Нет правок для отмены".into()),
            Change::Redo if !job.can_redo() => return Err("Нет правок для повтора".into()),
            Change::Target(_) => self.page = Page::Post,
            _ => {}
        }
        let bed = job.doc().bed_mm;
        job.apply(action)?;
        if !matches!(action, Change::Select(_)) {
            self.issue = 0;
        }
        if bed != job.doc().bed_mm || matches!(action, Change::Add(_)) {
            self.view = bed::View::default();
        }
        self.reveal();
        Ok(())
    }

    fn can_edit(&self) -> bool {
        self.busy.is_none() && self.pending.is_none() && self.edit.is_none()
    }

    fn act(&mut self, cmd: Cmd, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy.is_some()
            || (self.pending.is_some() && !matches!(cmd, Cmd::Replace | Cmd::Cancel))
        {
            return;
        }
        window.focus(&self.focus, cx);
        self.notice = None;
        if let Err(e) = self.dispatch(cmd, window, cx) {
            self.notice = Some((e, BAD));
        }
        cx.notify();
    }

    fn dispatch(
        &mut self,
        cmd: Cmd,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        if self.edit.is_some()
            && !matches!(
                cmd,
                Cmd::Commit | Cmd::Cancel | Cmd::Replace | Cmd::Help | Cmd::Browser
            )
        {
            return Err(
                "Сначала подтвердите ввод клавишей Enter или отмените клавишей Esc.".into(),
            );
        }
        match cmd {
            Cmd::Open => self.dialog(false, window, cx),
            Cmd::Save if self.job.is_none() => return Err("Нет проекта для сохранения".into()),
            Cmd::Save => self.dialog(true, window, cx),
            Cmd::Demo => self.request(None, window, cx),
            Cmd::Replace => {
                if let Some(path) = self.pending.take() {
                    self.load(path, window, cx);
                }
            }
            Cmd::Cancel => {
                if self.pending.take().is_none() {
                    self.edit = None;
                }
            }
            Cmd::Help => self.help = !self.help,
            Cmd::Browser => {
                self.browser = !self.browser;
                if self.browser {
                    self.reveal();
                }
            }
            Cmd::Page(page) => self.set_page(page, window, cx),
            Cmd::Issue(index) => self.issue = index,
            Cmd::Apply(action) => self.change(action)?,
            Cmd::Toggle(id) => {
                if self.selected().is_none_or(|op| op.id != id) {
                    self.change(Change::Select(id))?;
                }
                if let Some(op) = self.selected().filter(|op| op.id == id) {
                    self.change(Change::Enable(!op.enabled))?;
                }
            }
            Cmd::Edit(field) => {
                self.page = field.page();
                self.edit = Some(Edit::new(field, self.job.as_ref().ok_or("Нет проекта")?)?);
            }
            Cmd::Commit => {
                if let Some(edit) = &self.edit {
                    self.change(edit.action(self.job.as_ref().ok_or("Нет проекта")?)?)?;
                    self.edit = None;
                }
            }
            Cmd::Step(field, sign) => {
                self.change(field.step(self.job.as_ref().ok_or("Нет проекта")?, sign)?)?;
            }
            Cmd::Fit => self.view = bed::View::default(),
            Cmd::Zoom(factor) => self.view.zoom(factor, None),
            Cmd::Travels => self.travels = !self.travels,
        }
        Ok(())
    }
}

impl Render for LaserPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let compact = window.viewport_size().width < px(1180.);
        let mut pane = col()
            .size_full()
            .overflow_hidden()
            .bg(rgb(FIELD))
            .text_color(rgb(TEXT))
            .font_family(kit::FONT)
            .text_size(px(13.))
            .line_height(px(18.))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(self.toolbar(compact, cx))
            .children(self.task_tip(cx))
            .children(self.confirmation(cx));
        if let Some((text, color)) = &self.notice {
            pane = pane.child(
                div()
                    .id("photon-notice")
                    .max_h(px(92.))
                    .flex_shrink_0()
                    .overflow_y_scroll()
                    .mx(px(8.))
                    .bg(rgb(HEAD))
                    .px_3()
                    .py_1()
                    .text_color(rgb(*color))
                    .child(text.clone()),
            );
        }
        if self.help {
            pane = pane.child(help());
        }
        if let Some(job) = &self.job {
            pane = pane
                .children(self.diagnostics(job, cx))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .p(px(8.))
                        .gap(px(8.))
                        .when(self.browser, |d| d.child(self.navigator(job, compact, cx)))
                        .child(self.stage(job, cx)),
                )
                .child(self.footer(job, compact));
        } else {
            pane = pane.child(
                row()
                    .flex_1()
                    .justify_center()
                    .text_color(rgb(MUTED))
                    .child(
                        self.busy
                            .unwrap_or("Откройте проект Photon, SVG, PNG или выберите «Пример»."),
                    ),
            );
        }
        pane
    }
}
