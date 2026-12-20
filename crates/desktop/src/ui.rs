//! Native viewer lifecycle based on GPUI's public API and CamCraft's viewer design notes.
mod accessories;
mod agent;
mod chrome;
mod create;
mod guide;
mod input;
mod kit;
mod laser;
mod mill;
mod post;
mod projects;
mod ribbon;
mod sessions;
mod shell;
mod stock;
mod strategies;
mod transport;
mod turn;
mod worker;
mod workspace;

use laser::LaserPane;

use crate::{
    Options,
    types::{Frame, Mode, Scene, Source, View},
};
use gpui::{prelude::*, *};
use std::{sync::Arc, time::Instant};

pub(crate) fn is_recording(source: &Source) -> bool {
    sessions::is_recording(source)
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Open,
    Recording,
    Mode(Mode),
    View(View),
    Play,
    Step(isize),
    Seek(usize),
    Stage(&'static str),
    Speed(f64),
    Tool,
    Section,
    Path,
    Allowance,
    Fit,
    Browser,
    Properties,
    Zoom(f32),
}

pub struct Desktop {
    photon: Option<Entity<LaserPane>>,
    laser_active: bool,
    turn: Option<crate::turn::Job>,
    turn_saved: Option<crate::turn::Setup>,
    turn_name: String,
    turn_active: bool,
    turn_page: ribbon::Page,
    page: ribbon::Page,
    notice: Option<String>,
    wizard: Option<create::Wizard>,
    draft: mill::Draft,
    stock_busy: bool,
    mill_new: bool,
    other: Option<Box<sessions::Parked>>,
    viewer: bool,
    pending: Option<workspace::Replace>,
    confirm_cancel: FocusHandle,
    confirm_discard: FocusHandle,
    model_vp: Option<glam::Mat4>,
    viewport_bounds: std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
    click_start: Option<Point<Pixels>>,
    worker: worker::Worker,
    generation: u64,
    source: Source,
    scene: Scene,
    shown: Option<Scene>,
    stats: Option<Frame>,
    summary: Option<worker::Summary>,
    transport: transport::Transport,
    image: Option<Arc<RenderImage>>,
    error: Option<String>,
    loading: bool,
    waiting: bool,
    submitted: Option<Scene>,
    last_tick: Instant,
    initial_frame: usize,
    initial_play: bool,
    dialog: bool,
    focus: FocusHandle,
    drag: Option<(MouseButton, Point<Pixels>)>,
    viewport_scale: f32,
    measured: bool,
    browser: bool,
    properties: bool,
    compact: bool,
    help_open: bool,
}

impl Desktop {
    pub fn new(options: Options, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        cx.on_release_in(window, |this, window, cx| {
            if let Some(image) = this.image.take() {
                cx.drop_image(image, Some(window));
            }
        })
        .detach();
        let mut this = Self {
            photon: None,
            laser_active: false,
            turn: None,
            turn_saved: None,
            turn_name: String::new(),
            turn_active: false,
            turn_page: ribbon::Page::Home,
            page: ribbon::Page::Home,
            notice: None,
            wizard: None,
            draft: Default::default(),
            stock_busy: false,
            mill_new: false,
            other: None,
            viewer: options.photon
                || (options.source.input.is_none() && !options.source.demo)
                || sessions::is_recording(&options.source),
            pending: None,
            confirm_cancel: cx.focus_handle(),
            confirm_discard: cx.focus_handle(),
            model_vp: None,
            viewport_bounds: Default::default(),
            click_start: None,
            worker: worker::Worker::new(),
            generation: 0,
            source: options.source,
            scene: Scene::default(),
            shown: None,
            stats: None,
            summary: None,
            transport: transport::Transport::new(0, 0, false),
            image: None,
            error: None,
            loading: false,
            waiting: false,
            submitted: None,
            last_tick: Instant::now(),
            initial_frame: options.frame,
            initial_play: options.play,
            dialog: false,
            focus,
            drag: None,
            viewport_scale: 1.,
            measured: false,
            browser: true,
            properties: false,
            compact: false,
            help_open: false,
        };
        this.protect_close(window, cx);
        if options.photon {
            let path = this.source.input.take();
            this.photon(path, window, cx);
        } else if options.turn {
            this.start_turn(window, cx);
        } else if options.new {
            this.open_new(window, cx);
        } else if this.source.input.as_deref().is_some_and(crate::is_project) {
            if let Some(path) = this.source.input.take() {
                this.prepare_open(path, false, window, cx);
            }
        } else if this.source.demo || this.source.input.is_some() {
            this.load(window, cx);
        }
        this
    }

    fn clear_picture(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model_vp = None;
        self.viewport_bounds = Default::default();
        self.click_start = None;
        self.shown = None;
        self.stats = None;
        if let Some(image) = self.image.take() {
            cx.drop_image(image, Some(window));
        }
        self.drag = None;
        self.measured = false;
        self.waiting = false;
        self.submitted = None;
        self.last_tick = Instant::now();
    }

    fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.generation = self.generation.saturating_add(1);
        self.error = None;
        self.draft = Default::default();
        self.mill_new = false;
        self.summary = None;
        self.transport = transport::Transport::new(0, 0, false);
        self.scene = Scene::default();
        self.loading = true;
        self.clear_picture(window, cx);
        self.worker.load(self.generation, self.source.clone());
        cx.notify();
    }

    fn submit(&mut self) {
        if self.measured
            && self.error.is_none()
            && !self.waiting
            && !self.loading
            && self.summary.is_some()
            && self.submitted != Some(self.scene)
        {
            let mut overlay = self.draft.job.as_ref().and_then(|job| job.overlay.clone());
            if self.inspecting_stock() {
                if self.draft.stock.pending() {
                    return;
                }
                if let Some(frame) = &self.draft.stock.frame {
                    overlay = Some(frame.overlay.clone());
                }
            }
            self.worker.draw(self.generation, self.scene, overlay);
            self.submitted = Some(self.scene);
            self.waiting = true;
        }
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Drain completed work but upload only the newest picture. Never require it to
        // equal the desired scene: playback can advance faster than GPU readback.
        let mut newest = None;
        loop {
            let event = match self.worker.events.try_recv() {
                Ok(event) => event,
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.error =
                        Some("Поток визуализации остановлен. Перезапустите CamCraft.".into());
                    self.loading = false;
                    self.waiting = false;
                    self.transport.playing = false;
                    break;
                }
            };
            match event {
                worker::Event::Loaded {
                    generation,
                    summary,
                } if generation == self.generation => {
                    let history = summary.frames > 0;
                    self.transport = transport::Transport::new(
                        summary.frames,
                        self.initial_frame,
                        self.initial_play,
                    );
                    self.scene.frame = self.transport.frame;
                    self.scene.mode = if history { Mode::Preview } else { Mode::Model };
                    self.scene.tool = history;
                    self.fit();
                    self.drag = None;
                    if !history {
                        self.draft.job = summary.part.clone().map(crate::mill::Job::new);
                        self.draft.saved = self.draft.job.as_ref().map(|job| job.plan().clone());
                        self.scene.overlay_revision = 1;
                    }
                    self.summary = Some(summary);
                    self.loading = false;
                    self.last_tick = Instant::now();
                }
                worker::Event::Picture(picture) if picture.generation == self.generation => {
                    self.waiting = false;
                    if picture.scene.overlay_revision == self.scene.overlay_revision {
                        newest = Some(picture);
                    }
                }
                worker::Event::Error {
                    generation,
                    message,
                } if generation == self.generation => {
                    eprintln!("CamCraft: {message}");
                    self.error = Some(format!("Ошибка загрузки или визуализации. {message}"));
                    self.loading = false;
                    self.waiting = false;
                    self.transport.playing = false;
                }
                _ => {}
            }
        }
        if let Some(picture) = newest {
            let [w, h] = picture.scene.size;
            // GPUI RenderImage explicitly consumes BGRA, despite image's RGBA type.
            if let Some(buffer) = image::RgbaImage::from_raw(w, h, picture.pixels) {
                let image = Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]));
                if let Some(old) = self.image.replace(image) {
                    cx.drop_image(old, Some(window));
                }
                if self.shown.is_none() {
                    self.last_tick = Instant::now();
                }
                self.model_vp = Some(picture.model_vp);
                self.shown = Some(picture.scene);
                self.stats = picture.frame;
            } else {
                self.error = Some(
                    "Получено некорректное изображение. Откройте исходный файл повторно.".into(),
                );
                self.transport.playing = false;
            }
        }
        let now = Instant::now();
        if self.shown.is_some() && !self.laser_active {
            self.transport
                .advance(now.saturating_duration_since(self.last_tick));
        }
        self.last_tick = now;
        self.scene.frame = self.transport.frame;
        if self.error.is_none() {
            self.submit();
        }
        if self.loading || self.waiting || (self.transport.playing && !self.laser_active) {
            window.request_animation_frame();
        }
    }
}

impl Render for Desktop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.laser_active && !self.turn_active {
            self.tick(window, cx);
        }
        self.compact = window.viewport_size().width < px(1180.);
        let body = if self.laser_active
            && let Some(pane) = &self.photon
        {
            kit::col().flex_1().child(pane.clone())
        } else if self.turn_active {
            kit::col()
                .flex_1()
                .when(self.help_open, |body| body.child(self.shortcut_help(cx)))
                .child(self.turning_body(cx))
        } else {
            self.spatial_body(window, cx)
        };
        let body = div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .child(kit::col().flex_1().overflow_hidden().child(body))
            .when(self.page == ribbon::Page::Mcp, |row| {
                row.child(self.agent_panel(cx))
            });
        kit::col()
            .size_full()
            .relative()
            .bg(rgb(kit::FIELD))
            .text_color(rgb(kit::TEXT))
            .font_family(kit::FONT)
            .text_size(px(13.))
            .line_height(px(18.))
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(Self::global_key))
            .on_key_down(cx.listener(Self::shell_key))
            .child(self.switcher(cx))
            .when(
                matches!(self.active_tab(), sessions::Tab::Mill | sessions::Tab::Turn),
                |root| root.child(self.guidance(cx)),
            )
            .children(self.workspace_notice(cx))
            .child(body)
            .when(
                self.dialog && self.wizard.is_none() && self.pending.is_none(),
                |root| root.child(div().absolute().inset_0().occlude()),
            )
            .when(self.pending.is_some(), |root| {
                root.child(self.confirmation(cx))
            })
            .when(self.wizard.is_some(), |root| {
                root.child(self.wizard_panel(cx))
            })
    }
}
