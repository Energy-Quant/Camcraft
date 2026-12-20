//! Workspace navigation and local draft safeguards using GPUI window events.
use super::*;
use super::{projects::Ready, sessions::Tab};
use std::path::PathBuf;

pub(super) enum Replace {
    Ready(Box<Ready>),
    Close,
}

#[derive(Debug, Eq, PartialEq)]
enum Close {
    Allow,
    Wait,
    Confirm(&'static str),
}

fn close_policy(mill: bool, turn: bool, photon: bool, busy: bool) -> Close {
    if busy {
        return Close::Wait;
    }
    match (mill, turn, photon) {
        (true, true, true) => {
            Close::Confirm("Будут потеряны правки фрезерования, точения и Photon.")
        }
        (true, true, false) => Close::Confirm("Будут потеряны правки фрезерования и точения."),
        (true, false, true) => Close::Confirm("Будут потеряны правки фрезерования и Photon."),
        (false, true, true) => Close::Confirm("Будут потеряны правки точения и Photon."),
        (false, false, true) => Close::Confirm("Будут потеряны несохранённые правки Photon."),
        (true, false, false) => Close::Confirm("Будут потеряны правки фрезерования."),
        (false, true, false) => Close::Confirm("Будут потеряны правки точения."),
        (false, false, false) => Close::Allow,
    }
}

impl Desktop {
    pub(super) fn choose(&mut self, recording: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_navigate(cx) {
            self.navigation_refused(cx);
            return;
        }
        self.dialog = true;
        cx.spawn_in(window, async move |this, cx| {
            let dialog = rfd::AsyncFileDialog::new().set_title(if recording {
                "Открыть папку записи"
            } else {
                "Открыть модель, запись или проект Photon"
            });
            let selected = if recording {
                dialog.pick_folder().await
            } else {
                dialog
                    .add_filter(
                        "CamCraft и Photon",
                        &[
                            "ccjob", "stl", "step", "stp", "obj", "camproj", "json", "photon",
                            "svg", "png",
                        ],
                    )
                    .pick_file()
                    .await
            };
            let _ = this.update_in(cx, |this, window, cx| {
                this.dialog = false;
                if let Some(file) = selected {
                    let path = file.path().to_path_buf();
                    this.prepare_open(path, recording, window, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn file_busy(&self, cx: &App) -> bool {
        self.dialog || self.photon.as_ref().is_some_and(|p| p.read(cx).is_busy())
    }

    fn close_policy(&self, cx: &App) -> Close {
        let laser = self.photon.as_ref().map(|p| p.read(cx));
        close_policy(
            self.mill_dirty(),
            self.turn_dirty(),
            laser.is_some_and(LaserPane::dirty),
            self.file_busy(cx) || self.wizard.is_some(),
        )
    }

    fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.pending.is_some() {
            return false;
        }
        match self.close_policy(cx) {
            Close::Allow => true,
            Close::Wait => false,
            Close::Confirm(_) => {
                self.confirm(Replace::Close, window, cx);
                false
            }
        }
    }

    pub(super) fn protect_close(&self, window: &mut Window, cx: &mut Context<Self>) {
        let weak = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            weak.update(cx, |this, cx| this.request_close(window, cx))
                .unwrap_or(false)
        });
    }

    pub(super) fn request_replace(
        &mut self,
        next: Replace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let dirty = match &next {
            Replace::Ready(ready) => match ready.as_ref() {
                Ready::Mill(_, _, _, viewer) => !viewer && self.mill_dirty(),
                Ready::Turn(..) => self.turn_dirty(),
                Ready::Laser(..) => self.photon.as_ref().is_some_and(|p| p.read(cx).dirty()),
            },
            Replace::Close => false,
        };
        if dirty {
            self.confirm(next, window, cx);
        } else {
            self.replace(next, window, cx);
        }
    }

    fn confirm(&mut self, next: Replace, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel_photon_replacement(cx);
        self.pending = Some(next);
        self.drag = None;
        self.click_start = None;
        window.focus(&self.confirm_cancel, cx);
        cx.notify();
    }

    pub(super) fn restore_workspace_focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.laser_active
            && let Some(pane) = &self.photon
        {
            pane.update(cx, |pane, cx| pane.activate(window, cx));
        } else {
            window.focus(&self.focus, cx);
        }
    }

    fn cancel_confirmation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.pending = None;
        self.restore_workspace_focus(window, cx);
        cx.notify();
    }

    fn replace(&mut self, next: Replace, window: &mut Window, cx: &mut Context<Self>) {
        match next {
            Replace::Close => {
                if self.close_policy(cx) != Close::Wait {
                    window.remove_window();
                } else {
                    self.restore_workspace_focus(window, cx);
                    cx.notify();
                }
            }
            Replace::Ready(ready) => self.install_project(*ready, window, cx),
        }
    }

    pub(super) fn photon(
        &mut self,
        path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let entering = !self.laser_active;
        if entering {
            self.reset_workspace_chrome();
        }
        self.laser_active = true;
        self.turn_active = false;
        self.last_tick = Instant::now();
        if let Some(pane) = &self.photon {
            self.page = pane.update(cx, |pane, cx| {
                // A new sheet resets its own ribbon. Reopening the agent panel is explicit.
                if entering && pane.current_page() == ribbon::Page::Mcp {
                    pane.set_page(ribbon::Page::Home, window, cx);
                }
                if let Some(path) = path {
                    pane.open_path(path, window, cx);
                }
                pane.activate(window, cx);
                pane.current_page()
            });
        } else {
            let pane = cx.new(|cx| LaserPane::new(path, window, cx));
            self.observe_photon(&pane, cx);
            pane.update(cx, |pane, cx| pane.activate(window, cx));
            self.photon = Some(pane);
        }
        cx.notify();
    }

    pub(super) fn observe_photon(&self, pane: &Entity<LaserPane>, cx: &mut Context<Self>) {
        cx.observe(pane, |this, pane, cx| {
            if this.laser_active {
                this.page = pane.read(cx).current_page();
            }
            cx.notify();
        })
        .detach();
    }

    pub(super) fn cancel_photon_replacement(&self, cx: &mut Context<Self>) {
        if let Some(pane) = &self.photon {
            pane.update(cx, |pane, cx| pane.cancel_replacement(cx));
        }
    }

    pub(super) fn resume(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.laser_active {
            self.cancel_photon_replacement(cx);
        }
        self.laser_active = false;
        self.turn_active = false;
        self.reset_workspace_chrome();
        self.last_tick = Instant::now();
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub(super) fn demo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let source = Source {
            input: None,
            demo: true,
            machine: self.source.machine.clone(),
        };
        if self.can_navigate(cx) {
            self.prepare_mill(source, None, window, cx);
        } else {
            self.navigation_refused(cx);
        }
    }

    pub(super) fn global_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.wizard.is_some() {
            self.wizard_key(event, window, cx);
            return;
        }
        if self.pending.is_some() {
            let key = event.keystroke.key.as_str();
            if key == "escape" {
                self.cancel_confirmation(window, cx);
            } else if key == "tab" {
                let focus = if self.confirm_cancel.is_focused(window) {
                    &self.confirm_discard
                } else {
                    &self.confirm_cancel
                };
                window.focus(focus, cx);
            } else if matches!(key, "enter" | "space")
                && (self.confirm_cancel.is_focused(window)
                    || self.confirm_discard.is_focused(window))
            {
                return;
            }
            cx.stop_propagation();
            return;
        }
        if self.dialog {
            cx.stop_propagation();
            return;
        }
        if event.keystroke.modifiers.control && event.keystroke.key == "tab" {
            if !event.is_held {
                self.switch_workspace(
                    self.active_tab().next(event.keystroke.modifiers.shift),
                    window,
                    cx,
                );
            }
            cx.stop_propagation();
            return;
        }
        if self.laser_active
            && let Some(pane) = self.photon.as_ref()
            && pane.read(cx).allows_navigation()
            && matches!(event.keystroke.key.as_str(), "f6" | "F6")
        {
            window.focus_next(cx);
            cx.stop_propagation();
            return;
        }
        if (event.keystroke.modifiers.control || event.keystroke.modifiers.platform)
            && matches!(event.keystroke.key.as_str(), "w" | "ц")
        {
            if self.request_close(window, cx) {
                window.remove_window();
            }
            cx.stop_propagation();
            return;
        }
        if event.keystroke.modifiers.control || event.keystroke.modifiers.platform {
            let key = event.keystroke.key.as_str();
            if matches!(key, "n" | "т" | "o" | "щ" | "s" | "ы") {
                if !event.is_held {
                    if !self.can_navigate(cx) {
                        self.navigation_refused(cx);
                    } else {
                        match key {
                            "n" | "т" => self.open_new(window, cx),
                            "o" | "щ" => self.choose(false, window, cx),
                            _ => self.save_project(window, cx),
                        }
                    }
                }
                cx.stop_propagation();
                return;
            }
        }
        match event.keystroke.key.as_str() {
            "f8" | "F8" => self.demo(window, cx),
            "f9" | "F9" => self.switch_workspace(Tab::Laser, window, cx),
            "f10" | "F10" => {
                let tab = if self.viewer { Tab::View } else { Tab::Mill };
                self.switch_workspace(tab, window, cx);
            }
            _ => return,
        }
        cx.stop_propagation();
    }

    pub(super) fn confirmation(&self, cx: &mut Context<Self>) -> Div {
        let close = matches!(self.pending, Some(Replace::Close));
        let warning = if close {
            match self.close_policy(cx) {
                Close::Confirm(warning) => warning,
                Close::Wait => "Дождитесь завершения работы с файлом.",
                Close::Allow => "Закрыть окно?",
            }
        } else {
            match self.pending.as_ref() {
                Some(Replace::Ready(ready)) => match ready.as_ref() {
                    Ready::Turn(..) => "Изменения точения будут потеряны.",
                    Ready::Laser(..) => "Изменения Photon будут потеряны.",
                    Ready::Mill(..) => "Изменения фрезерования будут потеряны.",
                },
                _ => "Изменения фрезерования будут потеряны.",
            }
        };
        let confirm = if close {
            "Закрыть без сохранения"
        } else {
            "Заменить черновик"
        };
        div()
            .absolute()
            .inset_0()
            .occlude()
            .bg(rgba(0x151922a0))
            .flex()
            .items_start()
            .justify_center()
            .pt(px(162.))
            .px(px(8.))
            .child(
                kit::row()
                    .id("confirm-replace")
                    .role(Role::AlertDialog)
                    .aria_label(warning)
                    .gap(px(10.))
                    .rounded(px(7.))
                    .border_1()
                    .border_color(rgb(kit::LINE))
                    .bg(rgb(kit::HEAD))
                    .py(px(6.))
                    .px(px(12.))
                    .child(div().min_w_0().text_color(rgb(kit::WARN)).child(warning))
                    .child(
                        button("cancel", "Отмена", true, cx, Self::cancel_confirmation)
                            .track_focus(&self.confirm_cancel)
                            .aria_keyshortcuts("Escape")
                            .child("Отмена · Esc"),
                    )
                    .child(
                        button("discard", confirm, false, cx, |this, w, cx| {
                            if let Some(next) = this.pending.take() {
                                this.replace(next, w, cx);
                            }
                        })
                        .track_focus(&self.confirm_discard)
                        .child(confirm),
                    ),
            )
    }
}

pub(super) fn button(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    active: bool,
    cx: &mut Context<Desktop>,
    f: impl Fn(&mut Desktop, &mut Window, &mut Context<Desktop>) + Copy + 'static,
) -> Stateful<Div> {
    let invoke = cx.listener(move |this, _: &(), w, cx| f(this, w, cx));
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .tab_index(0)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .px(px(7.))
        .h(px(26.))
        .flex_shrink_0()
        .rounded(px(4.))
        .whitespace_nowrap()
        .text_color(rgb(if active { kit::SOFT } else { kit::TEXT }))
        .bg(rgb(if active { kit::SELECTED } else { kit::RAISED }))
        .hover(|s| s.bg(rgb(kit::HOVER)))
        .focus_visible(|s| {
            s.shadow(vec![gpui::BoxShadow {
                color: rgb(kit::BLUE).into(),
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(1.),
                inset: true,
            }])
        })
        .on_click(cx.listener(move |this, _, w, cx| {
            cx.stop_propagation();
            f(this, w, cx);
        }))
        .on_a11y_action(AccessibleAction::Click, move |_, w, cx| invoke(&(), w, cx))
}

#[cfg(test)]
mod tests {
    use super::{Close, close_policy};

    #[test]
    fn protects_hidden_edits_and_in_flight_copies() {
        assert_eq!(close_policy(false, false, false, false), Close::Allow);
        for (mill, turn, laser) in [
            (true, false, true),
            (false, false, true),
            (true, false, false),
            (false, true, false),
            (false, true, true),
            (true, true, false),
            (true, true, true),
        ] {
            let Close::Confirm(text) = close_policy(mill, turn, laser, false) else {
                panic!("unsaved job must be protected");
            };
            assert_eq!(text.contains("Photon"), laser);
            assert_eq!(text.contains("фрезерования"), mill);
            assert_eq!(text.contains("точения"), turn);
        }
        // During a save the editor is moved to the background, not just marked dirty.
        assert_eq!(close_policy(false, false, false, true), Close::Wait);
        assert_eq!(close_policy(true, true, true, true), Close::Wait);
    }
}
