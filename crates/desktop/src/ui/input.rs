//! Native viewport input from GPUI's public input API and local viewer design notes.
use super::{Action, Desktop, post::review::machine_view};
use crate::types::{Mode, View};
use gpui::{prelude::*, *};
use std::time::Instant;

impl Desktop {
    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.draft.job.is_some() && self.mill_key(event, window, cx) {
            cx.stop_propagation();
            return;
        }
        if event.keystroke.modifiers.control
            || event.keystroke.modifiers.platform
            || !self.camera_ready()
        {
            return;
        }
        let history = self.summary.as_ref().is_some_and(|s| s.frames > 0);
        let preview = history && self.scene.mode == Mode::Preview;
        let action = match event.keystroke.key.as_str() {
            "space" | " " if history => Action::Play,
            "left" if history => Action::Step(-1),
            "right" if history => Action::Step(1),
            "home" if history => Action::Seek(0),
            "end" if history => Action::Seek(usize::MAX),
            "f" | "F" | "а" | "А" => Action::Fit,
            "1" => Action::View(View::Part),
            "2" => Action::View(View::Top),
            "3" => Action::View(View::Front),
            "4" => Action::View(View::Right),
            "5" => Action::View(View::Table),
            "6" => Action::View(View::Machine),
            "7" => Action::Mode(Mode::Model),
            "8" if history => Action::Mode(Mode::Preview),
            "9" if preview => Action::Allowance,
            "0" if history => Action::Section,
            "p" | "P" | "з" | "З" if preview => Action::Path,
            "t" | "T" | "е" | "Е" if preview => Action::Tool,
            "+" | "=" => Action::Zoom(1.2),
            "-" => Action::Zoom(1. / 1.2),
            _ => return,
        };
        self.act(action, window, cx);
        cx.stop_propagation();
    }

    fn camera_ready(&self) -> bool {
        self.shown.is_some() && !self.loading && self.error.is_none()
    }

    pub(super) fn zoom(&mut self, scale: f32) {
        if self.camera_ready() && scale.is_finite() && scale > 0. {
            self.scene.zoom = (self.scene.zoom * scale).clamp(0.02, 100.);
        }
    }

    pub(super) fn viewport(&self, cx: &mut Context<Self>) -> Div {
        let weak = cx.weak_entity();
        let current_size = self.scene.size;
        let current_scale = self.viewport_scale;
        // Only measure the layout with the document's own ribbon and transport.
        let ready = self.summary.is_some();
        let measured = self.measured;
        let generation = self.generation;
        let viewer = self.viewer;
        let viewport_bounds = self.viewport_bounds.clone();
        let bounds = canvas(
            move |bounds, window, _| {
                viewport_bounds.set(Some(bounds));
                if !ready || bounds.size.width <= px(1.) || bounds.size.height <= px(1.) {
                    return;
                }
                let scale = window.scale_factor();
                let width = (f32::from(bounds.size.width) * scale).max(1.);
                let height = (f32::from(bounds.size.height) * scale).max(1.);
                let factor = (4096. / width.max(height)).min(1.);
                let dimension = |v: f32| (v * factor).round().clamp(1., 4096.) as u32;
                let size = [dimension(width), dimension(height)];
                let effective_scale = scale * factor;
                if !measured
                    || size != current_size
                    || (current_scale - effective_scale).abs() > 0.001
                {
                    window.on_next_frame(move |_, cx| {
                        let _ = weak.update(cx, |this, cx| {
                            if this.generation != generation || this.viewer != viewer {
                                return;
                            }
                            this.measured = true;
                            this.scene.size = size;
                            this.viewport_scale = effective_scale;
                            this.submit();
                            cx.notify();
                        });
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        // The input surface is a sibling of the floating panels so their buttons
        // and timeline cannot initiate a camera gesture.
        let surface = div()
            .id("viewport-input")
            .absolute()
            .size_full()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    if !this.camera_ready() {
                        return;
                    }
                    this.click_start = (this
                        .draft
                        .job
                        .as_ref()
                        .is_some_and(|job| !job.assembly_visible())
                        && !this.inspecting_stock()
                        && !machine_view(this.scene.view)
                        && this.shown == Some(this.scene)
                        && !this.waiting)
                        .then_some(event.position);
                    this.drag = Some((MouseButton::Left, event.position));
                    window.focus(&this.focus, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    if !this.camera_ready() {
                        return;
                    }
                    this.drag = Some((MouseButton::Middle, event.position));
                    window.focus(&this.focus, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    if !this.camera_ready() {
                        return;
                    }
                    this.drag = Some((MouseButton::Right, event.position));
                    window.focus(&this.focus, cx);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, event: &MouseUpEvent, w, cx| {
                    let left = matches!(this.drag.take(), Some((MouseButton::Left, _)));
                    if let Some(start) = this.click_start.take()
                        && left
                        && near(start, event.position)
                    {
                        this.pick(event.position, w, cx);
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if !this.camera_ready() {
                    this.drag = None;
                    return;
                }
                let Some((button, previous)) = this.drag else {
                    return;
                };
                if event.pressed_button != Some(button) {
                    this.drag = None;
                    return;
                }
                if button == MouseButton::Left
                    && let Some(start) = this.click_start
                {
                    if near(start, event.position) {
                        return;
                    }
                    this.click_start = None;
                }
                let dx = f32::from(event.position.x - previous.x);
                let dy = f32::from(event.position.y - previous.y);
                if !dx.is_finite() || !dy.is_finite() {
                    return;
                }
                this.drag = Some((button, event.position));
                if button == MouseButton::Left {
                    this.scene.yaw = (this.scene.yaw + dx * 0.008) % std::f32::consts::TAU;
                    this.scene.pitch = (this.scene.pitch + dy * 0.008).clamp(-1.5, 1.5);
                } else {
                    this.scene.pan[0] =
                        (this.scene.pan[0] + dx * this.viewport_scale).clamp(-100000., 100000.);
                    this.scene.pan[1] =
                        (this.scene.pan[1] + dy * this.viewport_scale).clamp(-100000., 100000.);
                }
                this.submit();
                cx.notify();
            }))
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                if super::worker::view_trace() {
                    eprintln!(
                        "CamCraft view scroll delta={:?} accepted={}",
                        event.delta,
                        this.camera_ready()
                    );
                }
                if !this.camera_ready() {
                    return;
                }
                this.click_start = None;
                let delta = match event.delta {
                    ScrollDelta::Pixels(p) => f32::from(p.y) * 0.002,
                    ScrollDelta::Lines(p) => p.y * 0.12,
                };
                if delta.is_finite() {
                    this.zoom(delta.clamp(-0.45, 0.45).exp());
                    this.submit();
                    cx.notify();
                }
                cx.stop_propagation();
            }));
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(bounds)
            .child(surface)
    }

    pub(super) fn message(&self) -> AnyElement {
        let text = if let Some(error) = &self.error {
            error.clone()
        } else if self.loading || self.summary.is_some() {
            "Загрузка документа и подготовка окна просмотра…".into()
        } else {
            "Создайте проект (Ctrl+N) или откройте файл (Ctrl+O).\n\
             Для папки записи выберите «Запись…» на первой вкладке ленты."
                .into()
        };
        div()
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(div().max_w(px(580.)).text_sm().child(text))
            .into_any_element()
    }
}

fn near(a: Point<Pixels>, b: Point<Pixels>) -> bool {
    f32::from(a.x - b.x).hypot(f32::from(a.y - b.y)) <= 3.
}

impl Desktop {
    pub(super) fn act(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        if action == Action::Open || action == Action::Recording {
            self.choose(action == Action::Recording, window, cx);
            return;
        }
        let Some(summary) = self.summary.as_ref() else {
            return;
        };
        let history = summary.frames > 0;
        if !history && matches!(action, Action::View(_) | Action::Mode(_)) && self.hnc_ready() {
            window.focus(&self.focus, cx);
        }
        match action {
            Action::Mode(Mode::Preview) if !history => return,
            Action::Mode(mode) => {
                self.scene.mode = mode;
                if mode == Mode::Model {
                    self.transport.playing = false;
                    if machine_view(self.scene.view) {
                        self.scene.view = View::Part;
                        self.fit();
                    }
                }
            }
            Action::View(view) => {
                if machine_view(view) {
                    if !summary.has_machine || (!history && !self.hnc_ready()) {
                        return;
                    }
                    self.scene.mode = Mode::Preview;
                } else if !history {
                    self.scene.mode = Mode::Model;
                }
                self.click_start = None;
                self.scene.view = view;
                self.fit();
            }
            Action::Play if history => {
                self.scene.mode = Mode::Preview;
                if self.transport.frame == self.transport.last && !self.transport.playing {
                    self.transport.seek(0);
                }
                self.transport.toggle();
                self.last_tick = Instant::now();
            }
            Action::Step(n) if history => {
                self.scene.mode = Mode::Preview;
                self.transport.playing = false;
                self.transport.step(n);
            }
            Action::Seek(n) if history => {
                self.scene.mode = Mode::Preview;
                self.transport.playing = false;
                self.transport.seek(n);
            }
            Action::Stage(stage) if history => {
                if let Some(index) = summary.stages.get(stage).copied() {
                    self.scene.mode = Mode::Preview;
                    self.transport.playing = false;
                    self.transport.seek(index);
                }
            }
            Action::Speed(speed) if history && speed.is_finite() => {
                self.transport.speed = speed.clamp(0.05, 32.)
            }
            Action::Tool if history => self.scene.tool = !self.scene.tool,
            Action::Section if history => self.scene.section = !self.scene.section,
            Action::Path if history => self.scene.path = !self.scene.path,
            Action::Allowance if history => self.scene.allowance = !self.scene.allowance,
            Action::Fit => self.fit(),
            Action::Browser => {
                if self.browser {
                    self.draft.pending_op = None;
                }
                self.browser = !self.browser;
            }
            Action::Properties if self.properties && self.draft.editing() => {
                self.run_edit_notice(cx);
                return;
            }
            Action::Properties => self.properties = !self.properties,
            Action::Zoom(scale) => self.zoom(scale),
            _ => return,
        }
        if !history {
            self.scene.tool = false;
            self.scene.path = false;
        }
        self.scene.frame = self.transport.frame;
        self.submit();
        cx.notify();
    }

    pub(super) fn fit(&mut self) {
        self.scene.zoom = 1.;
        self.scene.yaw = 0.;
        self.scene.pitch = 0.;
        self.scene.pan = [0.; 2];
    }
}
