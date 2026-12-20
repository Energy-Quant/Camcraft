//! Transactional local project actions from the CamCraft Studio Ribbon contract.
use super::{
    Desktop, LaserPane, Scene, Source, create, sessions::Tab, transport, worker, workspace::Replace,
};
use crate::{mill, post, project, turn};
use gpui::{prelude::*, *};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

const GENERATION: u64 = 1;

pub(super) enum Ready {
    Mill(Source, Box<worker::Prepared>, bool, bool),
    Turn(String, turn::Job, bool),
    Laser(String),
}

enum ToSave {
    Mill(String, Arc<crate::surfaces::Part>, mill::Plan),
    Turn(String, turn::Setup),
}

impl ToSave {
    fn write(&self, path: &Path) -> Result<(), String> {
        let data = match self {
            Self::Mill(name, part, plan) => project::mill_plan(name, part, plan),
            Self::Turn(name, setup) => project::turn(name, *setup),
        }?;
        project::save(path, &data)
    }
}

impl Desktop {
    pub(super) fn create_project(
        &mut self,
        request: create::Request,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.wizard = None;
        if !self.can_navigate(cx) {
            self.navigation_refused(cx);
            self.restore_workspace_focus(w, cx);
            return;
        }
        let create::Request { name, kind } = request;
        match kind {
            create::Kind::Mill { axes, import: true } => {
                self.dialog = true;
                self.notice = None;
                cx.spawn_in(w, async move |this, cx| {
                    let selected = rfd::AsyncFileDialog::new()
                        .set_title("Импортировать модель для нового проекта")
                        .add_filter("3D-модели", &["stl", "step", "stp", "obj", "camproj"])
                        .pick_file()
                        .await;
                    let _ = this.update_in(cx, |this, w, cx| {
                        this.dialog = false;
                        if let Some(file) = selected {
                            let source = Source {
                                input: Some(file.path().to_path_buf()),
                                machine: this.source.machine.clone(),
                                demo: false,
                            };
                            this.prepare_mill(source, Some((name, axes)), w, cx);
                        } else {
                            this.restore_workspace_focus(w, cx);
                            cx.notify();
                        }
                    });
                })
                .detach();
                cx.notify();
            }
            create::Kind::Mill {
                axes,
                import: false,
            } => {
                let source = Source {
                    machine: self.source.machine.clone(),
                    demo: true,
                    ..Default::default()
                };
                self.prepare_mill(source, Some((name, axes)), w, cx);
            }
            create::Kind::Turn => self.new_turn(name, w, cx),
            create::Kind::Laser => {
                self.request_replace(Replace::Ready(Box::new(Ready::Laser(name))), w, cx)
            }
        }
    }

    pub(super) fn prepare_open(
        &mut self,
        path: PathBuf,
        recording: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !recording && crate::is_photon(&path) {
            self.photon(Some(path), w, cx);
            return;
        }
        let viewer = recording || path.file_name().is_some_and(|s| s == "posted.json");
        let source = Source {
            input: Some(path.clone()),
            machine: self.source.machine.clone(),
            demo: false,
        };
        if !recording && crate::is_project(&path) {
            self.prepare(w, cx, move || match project::open(&path)? {
                project::Opened::Mill(doc, job) => {
                    let prepared =
                        worker::prepare(source.clone(), GENERATION, Some((doc, job)), None)?;
                    Ok(Ready::Mill(source, Box::new(prepared), false, false))
                }
                project::Opened::Turn(name, job) => Ok(Ready::Turn(name, job, false)),
            });
        } else if viewer {
            self.prepare(w, cx, move || {
                let prepared = worker::prepare(source.clone(), GENERATION, None, None)?;
                Ok(Ready::Mill(source, Box::new(prepared), false, true))
            });
        } else {
            self.prepare_mill(source, None, w, cx);
        }
    }

    pub(super) fn prepare_mill(
        &mut self,
        source: Source,
        new: Option<(String, post::Axes)>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prepare(w, cx, move || {
            let fresh = new.is_some();
            let prepared = worker::prepare(source.clone(), GENERATION, None, new)?;
            if fresh && prepared.job.is_none() {
                return Err("Модель не образует редактируемую деталь.".into());
            }
            Ok(Ready::Mill(source, Box::new(prepared), fresh, false))
        });
    }

    fn prepare(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
        build: impl FnOnce() -> Result<Ready, String> + Send + 'static,
    ) {
        self.dialog = true;
        self.notice = Some("Подготовка проекта…".into());
        let task = cx.background_spawn(async move { build() });
        cx.spawn_in(w, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.dialog = false;
                this.notice = None;
                match result {
                    Ok(ready) => this.request_replace(Replace::Ready(Box::new(ready)), w, cx),
                    Err(e) => {
                        this.notice = Some(format!("Не удалось открыть проект. {e}"));
                        this.restore_workspace_focus(w, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn install_project(&mut self, ready: Ready, w: &mut Window, cx: &mut Context<Self>) {
        match ready {
            Ready::Mill(source, prepared, fresh, viewer) => {
                let worker::Prepared {
                    worker,
                    summary,
                    job,
                } = *prepared;
                let job = if viewer {
                    None
                } else {
                    job.or_else(|| summary.part.clone().map(mill::Job::new))
                };
                self.select_3d(viewer, w, cx);
                self.resume(w, cx);
                self.clear_picture(w, cx);
                self.worker = worker;
                self.generation = GENERATION;
                self.source = source;
                self.scene = Scene::default();
                self.draft.stock.cancel_running();
                self.draft = Default::default();
                self.mill_new = fresh;
                self.draft.saved = if fresh {
                    None
                } else {
                    job.as_ref().map(|job| job.plan().clone())
                };
                self.draft.job = job;
                let frames = summary.frames;
                self.summary = Some(summary);
                self.transport = transport::Transport::new(frames, 0, false);
                if viewer {
                    self.scene.mode = super::Mode::Preview;
                    self.scene.tool = frames > 0;
                } else {
                    self.scene.overlay_revision = 1;
                    self.restore_review();
                }
                self.initial_frame = 0;
                self.initial_play = false;
                self.loading = false;
                self.error = None;
                self.fit();
            }
            Ready::Turn(name, job, fresh) => {
                self.turn_saved = (!fresh).then_some(job.setup);
                self.turn_name = name;
                self.turn = Some(job);
                self.turn_page = super::ribbon::Page::Home;
                self.show_turn(w, cx);
            }
            Ready::Laser(name) => {
                self.reset_workspace_chrome();
                self.laser_active = true;
                self.turn_active = false;
                if let Some(pane) = &self.photon {
                    pane.update(cx, |p, c| p.new_project(name, w, c));
                } else {
                    let pane = cx.new(|c| LaserPane::blank(name, w, c));
                    self.observe_photon(&pane, cx);
                    self.photon = Some(pane);
                }
            }
        }
        cx.notify();
    }

    pub(super) fn show_turn(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.laser_active {
            self.cancel_photon_replacement(cx);
        }
        self.laser_active = false;
        self.turn_active = true;
        self.reset_workspace_chrome();
        self.restore_workspace_focus(w, cx);
        cx.notify();
    }

    pub(super) fn start_turn(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.pending.is_some() || self.turn.is_some() {
            return;
        }
        self.new_turn("Учебный ступенчатый вал".into(), w, cx);
        self.turn_saved = self.turn.as_ref().map(|job| job.setup);
    }

    fn new_turn(&mut self, name: String, w: &mut Window, cx: &mut Context<Self>) {
        match turn::Job::new(turn::Setup::default()) {
            Ok(job) => self.request_replace(
                Replace::Ready(Box::new(Ready::Turn(name, job, true))),
                w,
                cx,
            ),
            Err(e) => {
                self.notice = Some(e);
                self.restore_workspace_focus(w, cx);
                cx.notify();
            }
        }
    }

    pub(super) fn history(&mut self, redo: bool, w: &mut Window, cx: &mut Context<Self>) {
        if !self.can_navigate(cx) {
            self.navigation_refused(cx);
            return;
        }
        match self.active_tab() {
            Tab::Mill => self.mill_command(
                if redo {
                    mill::Command::Redo
                } else {
                    mill::Command::Undo
                },
                w,
                cx,
            ),
            Tab::Laser => {
                if let Some(pane) = &self.photon {
                    pane.update(cx, |p, c| p.history(redo, w, c));
                }
            }
            Tab::Turn => {
                if let Some(job) = &mut self.turn {
                    let result = if redo { job.redo() } else { job.undo() };
                    self.notice = result.err();
                    self.restore_workspace_focus(w, cx);
                    cx.notify();
                }
            }
            Tab::View => {}
        }
    }

    pub(super) fn change_profile(
        &mut self,
        profile: post::Profile,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_navigate(cx) {
            self.navigation_refused(cx);
            return;
        }
        match self.active_tab() {
            Tab::Mill => self.mill_command(mill::Command::Profile(profile), w, cx),
            Tab::Turn => {
                if let Some(job) = &mut self.turn {
                    let setup = turn::Setup {
                        profile,
                        ..job.setup
                    };
                    self.notice = job.apply(setup).err();
                    self.restore_workspace_focus(w, cx);
                    cx.notify();
                }
            }
            Tab::Laser | Tab::View => {}
        }
    }

    pub(super) fn save_project(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.can_navigate(cx) || self.file_busy(cx) {
            self.navigation_refused(cx);
            return;
        }
        let data = match self.active_tab() {
            Tab::Mill => self.draft.job.as_ref().map(|job| {
                ToSave::Mill(
                    self.current_name(cx),
                    Arc::clone(&job.part),
                    job.plan().clone(),
                )
            }),
            Tab::Turn => self
                .turn
                .as_ref()
                .map(|job| ToSave::Turn(self.turn_name.clone(), job.setup)),
            Tab::Laser => {
                if let Some(pane) = &self.photon {
                    pane.update(cx, |p, c| p.save_dialog(w, c));
                }
                return;
            }
            Tab::View => None,
        };
        let Some(data) = data else {
            self.notice = Some("Нет редактируемого проекта для сохранения.".into());
            cx.notify();
            return;
        };
        self.dialog = true;
        self.notice = None;
        cx.spawn_in(w, async move |this, cx| {
            let selected = rfd::AsyncFileDialog::new()
                .set_title("Новая копия проекта без перезаписи")
                .set_file_name("camcraft.ccjob")
                .add_filter("Проект CamCraft", &["ccjob"])
                .save_file()
                .await;
            let result = if let Some(file) = selected {
                let mut path = file.path().to_path_buf();
                if path.extension().is_none() {
                    path.set_extension("ccjob");
                }
                if crate::is_project(&path) {
                    let (saved, result) = cx
                        .background_executor()
                        .spawn(async move {
                            let result = data.write(&path);
                            (data, result)
                        })
                        .await;
                    Some((Some(saved), result))
                } else {
                    Some((None, Err("Для копии укажите расширение .ccjob.".into())))
                }
            } else {
                None
            };
            let _ = this.update_in(cx, |this, w, cx| {
                this.dialog = false;
                if let Some((saved, result)) = result {
                    this.notice = Some(match result {
                        Ok(()) => {
                            match saved {
                                Some(ToSave::Mill(_, _, plan)) => {
                                    this.draft.saved = Some(plan);
                                    this.mill_new = false;
                                }
                                Some(ToSave::Turn(_, setup)) => this.turn_saved = Some(setup),
                                None => {}
                            }
                            "Копия проекта сохранена.".into()
                        }
                        Err(e) => format!("Не удалось сохранить копию. {e}"),
                    });
                }
                this.restore_workspace_focus(w, cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
