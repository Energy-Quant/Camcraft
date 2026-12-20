//! Background loading and rendering for the native viewer, based on local design notes.
use crate::data;
use crate::mill::{Job, Setup};
use crate::post::{Axes, Process, Profile};
use crate::render::Renderer;
use crate::types::{Document, Frame, Label, Overlay, Scene, Source};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::thread::{self, JoinHandle};

/// The UI must only display the scene associated with these pixels.
pub struct Picture {
    pub generation: u64,
    pub scene: Scene,
    pub pixels: Vec<u8>,
    pub frame: Option<Frame>,
    pub model_vp: glam::Mat4,
}

pub struct Summary {
    pub name: String,
    pub frames: usize,
    pub labels: Vec<Label>,
    pub stages: std::collections::BTreeMap<String, usize>,
    pub pitch: Option<f32>,
    pub cutter: Option<(f32, f32)>,
    pub has_machine: bool,
    pub machine_error: Option<String>,
    pub notes: Vec<String>,
    pub part: Option<Arc<crate::surfaces::Part>>,
}

pub enum Event {
    Loaded { generation: u64, summary: Summary },
    Picture(Picture),
    Error { generation: u64, message: String },
}

pub struct Prepared {
    pub worker: Worker,
    pub summary: Summary,
    pub job: Option<Job>,
}

type Current = (u64, Document, Renderer);

/// Called on a background thread. The caller can swap workers on success and
/// request the first draw directly; there is no additional Loaded event.
pub fn prepare(
    source: Source,
    generation: u64,
    project: Option<(Document, Job)>,
    new_mill: Option<(String, Axes)>,
) -> Result<Prepared, String> {
    let (current, summary, job) = load_current(&source, generation, project, new_mill)
        .map_err(|message| format!("Не удалось подготовить документ: {message}"))?;
    let worker = Worker::with_current(Some(current));
    if let Err((_, message)) = &worker.thread {
        return Err(message.clone());
    }
    Ok(Prepared {
        worker,
        summary,
        job,
    })
}

fn load_current(
    source: &Source,
    generation: u64,
    project: Option<(Document, Job)>,
    new_mill: Option<(String, Axes)>,
) -> Result<(Current, Summary, Option<Job>), String> {
    let (mut doc, job) = match project {
        Some((doc, job)) => (doc, Some(job)),
        None => (data::load(source)?, None),
    };
    let (mut summary, job) = inspect(&mut doc, job, new_mill)?;
    if doc.history.is_none() && summary.part.is_some() {
        match crate::geometry::review::load_machine(source.machine.as_deref()) {
            Ok(meshes) => {
                doc.meshes.extend(meshes);
                doc.has_machine = true;
                summary.has_machine = true;
            }
            Err(message) => summary.machine_error = Some(message),
        }
    }
    let renderer = Renderer::new(&doc)?;
    Ok(((generation, doc, renderer), summary, job))
}

fn inspect(
    doc: &mut Document,
    mut job: Option<Job>,
    new_mill: Option<(String, Axes)>,
) -> Result<(Summary, Option<Job>), String> {
    let mut stages = std::collections::BTreeMap::new();
    let part = if let Some(history) = &doc.history {
        if new_mill.is_some() || job.is_some() {
            return Err("Для фрезерования нужна модель детали, а не запись расчёта.".into());
        }
        for (i, label) in history.labels.iter().enumerate() {
            stages.entry(label.stage.clone()).or_insert(i);
        }
        None
    } else if let Some(existing) = &job {
        if new_mill.is_some() {
            return Err("Нельзя одновременно открыть проект и создать новое задание.".into());
        }
        Some(Arc::clone(&existing.part))
    } else {
        let recognized = crate::surfaces::recognize(&doc.meshes).map(Arc::new);
        if let Some((name, axes)) = new_mill {
            let part = recognized.map_err(|message| {
                format!("Не удалось распознать деталь для фрезерования: {message}")
            })?;
            let setup = Setup {
                axes,
                profile: Profile::new(Process::Mill(axes)),
                ..Job::new(Arc::clone(&part)).setup
            };
            job = Some(Job::restore(Arc::clone(&part), setup)?);
            doc.name = name;
            Some(part)
        } else {
            recognized
                .inspect_err(|message| {
                    doc.notes
                        .push(format!("Не удалось распознать грани: {message}"));
                })
                .ok()
        }
    };
    let history = doc.history.as_ref();
    let summary = Summary {
        name: doc.name.clone(),
        frames: history.map_or(0, |h| h.frames.len()),
        labels: history.map_or_else(Vec::new, |h| h.labels.clone()),
        stages,
        pitch: history.map(|h| h.pitch),
        cutter: history.map(|h| (h.radius, h.flute)),
        has_machine: doc.has_machine,
        machine_error: None,
        notes: doc.notes.clone(),
        part,
    };
    Ok((summary, job))
}

#[derive(Default)]
struct Pending {
    load: Option<(u64, Source)>,
    draw: Option<(u64, Scene, Option<Arc<Overlay>>)>,
    stop: bool,
}

/// A single worker owns both document and GPU renderer; pending draws coalesce.
pub struct Worker {
    pending: Arc<(Mutex<Pending>, Condvar)>,
    pub events: mpsc::Receiver<Event>,
    thread: Result<Option<JoinHandle<()>>, (mpsc::Sender<Event>, String)>,
}

impl Worker {
    pub fn new() -> Self {
        Self::with_current(None)
    }

    fn with_current(current: Option<Current>) -> Self {
        let pending = Arc::new((Mutex::new(Pending::default()), Condvar::new()));
        let (sender, events) = mpsc::channel();
        let shared = Arc::clone(&pending);
        // The legacy constructor cannot return an error. Report a failed start
        // on its first request, once the generation is known.
        let report = sender.clone();
        let thread = thread::Builder::new()
            .spawn(move || run(shared, sender, current))
            .map(Some)
            .map_err(|error| {
                (
                    report,
                    format!("Не удалось запустить поток визуализации: {error}"),
                )
            });
        Self {
            pending,
            events,
            thread,
        }
    }

    pub fn load(&self, generation: u64, source: Source) {
        self.request(generation, |pending| {
            pending.load = Some((generation, source));
            pending.draw = None;
        });
    }

    pub fn draw(&self, generation: u64, scene: Scene, overlay: Option<Arc<Overlay>>) {
        self.request(generation, |pending| {
            pending.draw = Some((generation, scene, overlay));
        });
    }

    fn request(&self, generation: u64, update: impl FnOnce(&mut Pending)) {
        if let Err((sender, message)) = &self.thread {
            let _ = sender.send(Event::Error {
                generation,
                message: message.clone(),
            });
            return;
        }
        let (lock, wake) = &*self.pending;
        if let Ok(mut pending) = lock.lock() {
            update(&mut pending);
            wake.notify_one();
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let (lock, wake) = &*self.pending;
        if let Ok(mut pending) = lock.lock() {
            pending.stop = true;
            wake.notify_one();
        }
        // Release the device before the last window can tear down the graphics runtime.
        // run() sends over an unbounded channel and never waits for the UI.
        if let Ok(handle) = &mut self.thread
            && let Some(handle) = handle.take()
            && handle.join().is_err()
        {
            eprintln!("CamCraft: поток визуализации завершился с ошибкой.");
        }
    }
}

fn run(
    shared: Arc<(Mutex<Pending>, Condvar)>,
    sender: mpsc::Sender<Event>,
    mut current: Option<Current>,
) {
    loop {
        let (load, draw) = {
            let (lock, wake) = &*shared;
            let Ok(mut pending) = lock.lock() else { return };
            while !pending.stop && pending.load.is_none() && pending.draw.is_none() {
                let Ok(next) = wake.wait(pending) else { return };
                pending = next;
            }
            if pending.stop {
                return;
            }
            (pending.load.take(), pending.draw.take())
        };
        if let Some((generation, source)) = load {
            let event = match load_current(&source, generation, None, None) {
                Ok((next, summary, _)) => {
                    current = Some(next);
                    Event::Loaded {
                        generation,
                        summary,
                    }
                }
                Err(message) => Event::Error {
                    generation,
                    message,
                },
            };
            if sender.send(event).is_err() {
                return;
            }
        }
        if let Some((generation, scene, overlay)) = draw {
            render(&mut current, generation, scene, overlay.as_ref(), &sender);
        }
    }
}

pub(super) fn view_trace() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("CAMCRAFT_VIEW_TRACE").is_some())
}

fn render(
    current: &mut Option<Current>,
    generation: u64,
    scene: Scene,
    overlay: Option<&Arc<Overlay>>,
    sender: &mpsc::Sender<Event>,
) {
    let Some((active, doc, renderer)) = current else {
        return;
    };
    if *active != generation {
        return;
    }
    if view_trace() {
        eprintln!(
            "CamCraft view render generation={generation} view={:?} mode={:?} zoom={} pitch={} yaw={} pan={:?} size={:?} frame={}",
            scene.view,
            scene.mode,
            scene.zoom,
            scene.pitch,
            scene.yaw,
            scene.pan,
            scene.size,
            scene.frame
        );
    }
    let event = match renderer.draw(doc, &scene, overlay) {
        Ok((pixels, model_vp)) => Event::Picture(Picture {
            generation,
            scene,
            pixels,
            model_vp,
            frame: doc
                .history
                .as_ref()
                .and_then(|h| h.frames.get(scene.frame))
                .copied(),
        }),
        Err(message) => Event::Error {
            generation,
            message,
        },
    };
    let _ = sender.send(event);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{surfaces, types::History};

    #[test]
    fn worker_drop_waits_for_renderer_teardown() {
        let pending = Arc::new((Mutex::new(Pending::default()), Condvar::new()));
        let shared = pending.clone();
        let (sender, events) = mpsc::channel();
        let (done, finished) = mpsc::channel();
        let handle = thread::spawn(move || {
            run(shared, sender, None);
            // Stand in for the renderer releasing the device after the stop signal.
            thread::sleep(std::time::Duration::from_millis(35));
            let _ = done.send(());
        });
        let worker = Worker {
            pending,
            events,
            thread: Ok(Some(handle)),
        };
        drop(worker);
        assert_eq!(
            finished.try_recv(),
            Ok(()),
            "renderer teardown outlived its owner"
        );
    }

    #[test]
    fn new_job_starts_with_the_requested_axes_and_no_edits() -> Result<(), String> {
        for axes in Axes::ALL {
            let mut doc = surfaces::demo();
            let (summary, job) = inspect(&mut doc, None, Some(("Плита".into(), axes)))?;
            let job = job.ok_or("Нет задания")?;
            assert_eq!(doc.name, "Плита");
            assert_eq!(summary.name, doc.name);
            assert!(doc.history.is_none());
            assert_eq!(job.setup.axes, axes);
            assert_eq!(job.setup.profile, Profile::new(Process::Mill(axes)));
            assert!(!job.setup.build && !job.can_undo() && !job.can_redo());
            assert!(Arc::ptr_eq(&summary.part.ok_or("Нет детали")?, &job.part));
        }
        Ok(())
    }

    #[test]
    fn project_reuses_the_validated_part_and_setup() -> Result<(), String> {
        let mut doc = surfaces::demo();
        let (_, job) = inspect(&mut doc, None, Some(("Корпус".into(), Axes::Indexed)))?;
        let job = job.ok_or("Нет задания")?;
        let part = Arc::clone(&job.part);
        let setup = job.setup;
        let (summary, job) = inspect(&mut doc, Some(job), None)?;
        assert_eq!(summary.name, "Корпус");
        assert!(Arc::ptr_eq(&summary.part.ok_or("Нет детали")?, &part));
        assert_eq!(job.ok_or("Нет задания")?.setup, setup);
        Ok(())
    }

    #[test]
    fn recognition_failure_blocks_creation_but_not_viewing() -> Result<(), String> {
        let mut doc = surfaces::demo();
        doc.meshes.clear();
        let name = doc.name.clone();
        assert!(inspect(&mut doc, None, Some(("Плита".into(), Axes::Three))).is_err());
        assert_eq!(doc.name, name);
        let (summary, job) = inspect(&mut doc, None, None)?;
        assert!(job.is_none() && summary.part.is_none());
        assert!(summary.notes.iter().any(|n| n.contains("распознать грани")));
        Ok(())
    }

    #[test]
    fn a_recording_is_not_a_milling_model_even_with_recognizable_meshes() -> Result<(), String> {
        let mut doc = surfaces::demo();
        doc.history = Some(History {
            frames: Vec::new(),
            labels: Vec::new(),
            cells: Vec::new(),
            dims: [1; 3],
            low: [0.0; 3],
            pitch: 0.25,
            radius: 3.0,
            flute: 12.0,
        });
        assert!(matches!(
            inspect(&mut doc, None, Some(("Плита".into(), Axes::Five))),
            Err(message) if message.contains("запись")
        ));
        let (summary, job) = inspect(&mut doc, None, None)?;
        assert!(job.is_none() && summary.part.is_none());
        assert_eq!(summary.pitch, Some(0.25));
        assert_eq!(summary.cutter, Some((3.0, 12.0)));
        Ok(())
    }
}
