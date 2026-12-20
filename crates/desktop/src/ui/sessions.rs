//! Two bounded, independent 3D documents from the CamCraft Studio workbench contract.
use super::*;
use std::mem;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tab {
    Mill,
    Turn,
    Laser,
    View,
}

impl Tab {
    pub(super) const ALL: [Self; 4] = [Self::Mill, Self::Turn, Self::Laser, Self::View];

    pub(super) fn info(self) -> (&'static str, &'static str, kit::Icon) {
        match self {
            Self::Mill => ("mill", "Фрезерование", kit::Icon::Tool),
            Self::Turn => ("turn", "Точение", kit::Icon::Turn),
            Self::View => ("view", "Просмотр", kit::Icon::Cube),
            Self::Laser => ("laser", "Лазер · Photon", kit::Icon::Laser),
        }
    }

    pub(super) fn next(self, reverse: bool) -> Self {
        let index = match self {
            Self::Mill => 0,
            Self::Turn => 1,
            Self::Laser => 2,
            Self::View => 3,
        };
        Self::ALL[(index + if reverse { 3 } else { 1 }) % Self::ALL.len()]
    }
}

pub(super) fn is_recording(source: &Source) -> bool {
    !source.demo
        && source
            .input
            .as_deref()
            .is_some_and(|p| p.is_dir() || p.file_name().is_some_and(|s| s == "posted.json"))
}

// Park the worker with its geometry, rather than re-reading a potentially changed file.
pub(super) struct Parked {
    draft: mill::Draft,
    mill_new: bool,
    worker: worker::Worker,
    generation: u64,
    source: Source,
    scene: Scene,
    summary: Option<worker::Summary>,
    transport: transport::Transport,
    error: Option<String>,
    loading: bool,
    initial_frame: usize,
    initial_play: bool,
}

impl Parked {
    fn empty(source: &Source) -> Self {
        Self {
            draft: Default::default(),
            mill_new: false,
            worker: worker::Worker::new(),
            generation: 0,
            source: Source {
                machine: source.machine.clone(),
                ..Default::default()
            },
            scene: Default::default(),
            summary: None,
            transport: transport::Transport::new(0, 0, false),
            error: None,
            loading: false,
            initial_frame: 0,
            initial_play: false,
        }
    }
}

impl Desktop {
    pub(super) fn active_tab(&self) -> Tab {
        if self.laser_active {
            Tab::Laser
        } else if self.turn_active {
            Tab::Turn
        } else if self.viewer {
            Tab::View
        } else {
            Tab::Mill
        }
    }

    pub(super) fn mill_dirty(&self) -> bool {
        if self.viewer {
            self.other
                .as_ref()
                .is_some_and(|p| p.mill_new || p.draft.dirty())
        } else {
            self.mill_new || self.draft.dirty()
        }
    }

    pub(super) fn turn_dirty(&self) -> bool {
        self.turn
            .as_ref()
            .is_some_and(|job| Some(job.setup) != self.turn_saved)
    }

    pub(super) fn current_dirty(&self, cx: &App) -> bool {
        match self.active_tab() {
            Tab::Mill => self.mill_dirty(),
            Tab::Turn => self.turn_dirty(),
            Tab::Laser => self.photon.as_ref().is_some_and(|p| p.read(cx).dirty()),
            Tab::View => false,
        }
    }

    pub(super) fn current_name(&self, cx: &App) -> String {
        match self.active_tab() {
            Tab::Mill | Tab::View => self.summary.as_ref().map_or_else(
                || {
                    if self.loading {
                        "Загрузка…".into()
                    } else {
                        "Документ не открыт".into()
                    }
                },
                |summary| summary.name.clone(),
            ),
            Tab::Turn if self.turn.is_some() => self.turn_name.clone(),
            Tab::Turn => "Нет токарного задания".into(),
            Tab::Laser => self.photon.as_ref().map_or_else(
                || "Нет проекта Photon".into(),
                |p| p.read(cx).document_title(),
            ),
        }
    }

    pub(super) fn can_navigate(&self, cx: &App) -> bool {
        if self.dialog || self.pending.is_some() || self.wizard.is_some() {
            return false;
        }
        match self.active_tab() {
            Tab::Mill => !self.loading && !self.draft.editing(),
            Tab::Laser => self
                .photon
                .as_ref()
                .is_none_or(|p| p.read(cx).allows_navigation()),
            Tab::View => !self.loading,
            Tab::Turn => true,
        }
    }

    pub(super) fn navigation_refused(&mut self, cx: &mut Context<Self>) {
        self.notice = Some("Завершите ввод или действие с файлом.".into());
        cx.notify();
    }

    pub(super) fn reset_workspace_chrome(&mut self) {
        self.park_stock();
        self.page = ribbon::Page::Home;
        self.notice = None;
        self.help_open = false;
        self.click_start = None;
        self.drag = None;
    }

    pub(super) fn select_3d(&mut self, viewer: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.viewer == viewer {
            return;
        }
        self.park_stock();
        let other = self
            .other
            .get_or_insert_with(|| Box::new(Parked::empty(&self.source)));
        self.transport.playing = false;
        self.initial_play = false;
        mem::swap(&mut self.draft, &mut other.draft);
        mem::swap(&mut self.mill_new, &mut other.mill_new);
        mem::swap(&mut self.worker, &mut other.worker);
        mem::swap(&mut self.generation, &mut other.generation);
        mem::swap(&mut self.source, &mut other.source);
        mem::swap(&mut self.scene, &mut other.scene);
        mem::swap(&mut self.summary, &mut other.summary);
        mem::swap(&mut self.transport, &mut other.transport);
        mem::swap(&mut self.error, &mut other.error);
        mem::swap(&mut self.loading, &mut other.loading);
        mem::swap(&mut self.initial_frame, &mut other.initial_frame);
        mem::swap(&mut self.initial_play, &mut other.initial_play);
        self.viewer = viewer;
        self.help_open = false;
        self.clear_picture(window, cx);
    }

    // Deck switches do not replace documents. Only an explicit open or F8 does.
    pub(super) fn switch_workspace(
        &mut self,
        tab: Tab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_navigate(cx) {
            self.navigation_refused(cx);
            return;
        }
        if tab == self.active_tab() {
            self.restore_workspace_focus(window, cx);
            return;
        }
        if tab == Tab::Laser {
            self.photon(None, window, cx);
            return;
        }
        if tab == Tab::Turn {
            if self.turn.is_none() {
                self.start_turn(window, cx);
            } else {
                self.show_turn(window, cx);
                self.page = self.turn_page;
            }
            return;
        }
        self.select_3d(tab == Tab::View, window, cx);
        self.resume(window, cx);
        if tab == Tab::Mill && self.draft.job.is_some() {
            self.page = self.draft.ribbon_page;
            if self.page == ribbon::Page::Stock {
                self.resume_stock(window, cx);
            }
        }
        if tab == Tab::Mill
            && !self.loading
            && self.summary.is_none()
            && self.error.is_none()
            && !self.source.demo
            && self.source.input.is_none()
        {
            self.demo(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Tab;

    #[test]
    fn process_tabs_do_not_route_through_the_example_shortcut() {
        let tabs = Tab::ALL.map(|t| {
            let (id, label, _) = t.info();
            (id, label)
        });
        assert_eq!(
            tabs,
            [
                ("mill", "Фрезерование"),
                ("turn", "Точение"),
                ("laser", "Лазер · Photon"),
                ("view", "Просмотр"),
            ]
        );
        assert_eq!(Tab::Mill.next(false), Tab::Turn);
        assert_eq!(Tab::Turn.next(false), Tab::Laser);
        assert_eq!(Tab::Laser.next(false), Tab::View);
        assert_eq!(Tab::View.next(false), Tab::Mill);
        for tab in Tab::ALL {
            assert_eq!(tab.next(false).next(true), tab);
        }
    }
}
