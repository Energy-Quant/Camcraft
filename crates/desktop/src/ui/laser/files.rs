//! Photon project lifetime, local file dialogs and copy-only saves per the CamCraft desktop brief.
use super::*;
use std::path::Path;

// A document title is user data, not a filesystem path. Only the suggestion is sanitized.
fn suggested_file(name: &str) -> String {
    let stem: String = name
        .trim()
        .chars()
        .take(56)
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("{stem}.photon")
}

fn insert_on_empty(job: Option<&Job>, path: Option<&Path>) -> bool {
    job.is_some_and(|job| job.doc().objects.is_empty())
        && path
            .and_then(Path::extension)
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("svg") || s.eq_ignore_ascii_case("png"))
}

impl LaserPane {
    pub(in crate::ui) fn open_path(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.activate(window, cx);
        self.request(Some(path), window, cx);
    }

    pub(super) fn request(
        &mut self,
        path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_edit() {
            self.notice = Some((
                "Файл не открыт. Завершите текущее действие в Photon.".into(),
                BAD,
            ));
        } else if self.dirty() && !insert_on_empty(self.job.as_ref(), path.as_deref()) {
            self.pending = Some(path);
            self.activate(window, cx);
        } else {
            self.load(path, window, cx);
        }
        cx.notify();
    }

    pub(super) fn install(&mut self, job: Result<Job, String>) {
        match job {
            Ok(job) => {
                self.job = Some(job);
                self.reset_sheet();
            }
            Err(e) => self.notice = Some((format!("Не удалось открыть проект. {e}"), BAD)),
        }
    }

    fn reset_sheet(&mut self) {
        self.page = Page::Home;
        self.edit = None;
        self.notice = None;
        self.issue = 0;
        self.help = false;
        self.view = bed::View::default();
        self.list = UniformListScrollHandle::new();
        self.reveal();
    }

    pub(super) fn load(
        &mut self,
        path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The built-in document is small and fixed. No delayed demo callback
        // may replace a named project created immediately after entering Photon.
        let Some(path) = path else {
            self.install(Job::demo());
            return;
        };
        let insert = insert_on_empty(self.job.as_ref(), Some(&path));
        self.busy = Some("Чтение и проверка проекта…");
        self.notice = None;
        let task = cx.background_spawn(async move { Job::load(&path) });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, _, cx| {
                this.busy = None;
                if insert && let Some(job) = this.job.as_mut() {
                    match result.and_then(|drawing| job.insert_drawing(drawing)) {
                        Ok(()) => this.reset_sheet(),
                        Err(e) => {
                            this.notice = Some((format!("Не удалось вставить рисунок. {e}"), BAD))
                        }
                    }
                } else {
                    this.install(result);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn dialog(&mut self, save: bool, window: &mut Window, cx: &mut Context<Self>) {
        let filename = suggested_file(&self.document_title());
        self.busy = Some("Выбор файла…");
        cx.spawn_in(window, async move |this, cx| {
            let dialog = rfd::AsyncFileDialog::new();
            let file = if save {
                dialog
                    .set_title("Новая копия проекта без перезаписи")
                    .add_filter("Проект Photon", &["photon"])
                    .set_file_name(filename.as_str())
                    .save_file()
                    .await
            } else {
                dialog
                    .set_title("Открыть проект или импортировать рисунок")
                    .add_filter("Photon, SVG, PNG", &["photon", "svg", "png"])
                    .pick_file()
                    .await
            };
            let _ = this.update_in(cx, |this, window, cx| {
                this.busy = None;
                if let Some(file) = file {
                    let mut path = file.path().to_path_buf();
                    if save {
                        if path.extension().is_none() {
                            path.set_extension("photon");
                        }
                        this.save(path, window, cx);
                    } else {
                        this.request(Some(path), window, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn save(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut job) = self.job.take() else {
            return;
        };
        self.busy = Some("Запись копии…");
        let task = cx.background_spawn(async move {
            let result = job
                .save_copy(&path)
                .map(|_| format!("Копия сохранена · {}", path.display()));
            (job, result)
        });
        cx.spawn_in(window, async move |this, cx| {
            let (job, result) = task.await;
            let _ = this.update_in(cx, |this, _, cx| {
                this.busy = None;
                this.job = Some(job);
                this.notice = Some(match result {
                    Ok(message) => (message, OK),
                    Err(e) => (format!("Не удалось сохранить копию. {e}"), BAD),
                });
                cx.notify();
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::{Change, Job, Mode, Primitive, Target, insert_on_empty, suggested_file};
    use photon_cam::{Shape, io};
    use std::path::Path;

    #[test]
    fn named_blank_keeps_real_geometry_through_history_and_native_round_trip() {
        let name = "Крышка П-3";
        let mut job = Job::blank(name.into()).unwrap();
        assert_eq!(suggested_file(name), "Крышка П-3.photon");
        assert!(job.doc().objects.is_empty() && job.doc().operations.is_empty());
        assert!(job.selected.is_none() && job.blocked && !job.can_undo());
        assert!(job.dirty() && job.strokes.is_empty());

        job.apply(Change::Add(Primitive::Rectangle)).unwrap();
        let first = job.operation().unwrap().id;
        let rect = &job.doc().objects[0];
        assert_eq!(rect.name, "Прямоугольник №1");
        assert!(matches!(rect.shape, Shape::Rect));
        assert_eq!(job.operation().unwrap().object_id, rect.id);
        assert_eq!(job.strokes[0].operation_id, first);
        assert_eq!(job.length_mm, 2. * (rect.size[0] + rect.size[1]));
        assert_eq!(job.outlines[0].lines[0], job.strokes[0].points);

        job.apply(Change::Add(Primitive::Circle)).unwrap();
        let second = job.operation().unwrap().id;
        let circle = &job.doc().objects[1];
        assert_eq!(circle.name, "Круг №2");
        assert_eq!(job.operation().unwrap().object_id, circle.id);
        assert_ne!(first, second);
        assert!(matches!(circle.shape, Shape::Ellipse));
        assert_eq!(circle.size[0], circle.size[1]);
        assert_eq!(job.strokes[1].operation_id, second);
        assert!(job.strokes[1].points.len() > 5);
        assert!(!job.blocked && job.length_mm > 200.);
        let pair = job.doc().clone();
        job.apply(Change::Undo).unwrap();
        assert_eq!(job.selected, Some(first));
        assert_eq!((job.strokes.len(), job.outlines.len()), (1, 1));
        job.apply(Change::Undo).unwrap();
        assert!(job.selected.is_none() && job.outlines.is_empty() && job.blocked);
        job.apply(Change::Redo).unwrap();
        job.apply(Change::Redo).unwrap();
        assert_eq!(job.selected, Some(second));
        assert_eq!(job.doc(), &pair);
        assert_eq!(job.outlines.len(), 2);

        job.apply(Change::Mode(Mode::Cut)).unwrap();
        job.apply(Change::Target(Target::Ruida)).unwrap();
        let bytes = serde_json::to_vec(job.doc()).unwrap();
        let reopened = io::load_document_bytes(&bytes).unwrap();
        assert_eq!(reopened.name, name);
        assert_eq!(reopened.machine_target.as_deref(), Some("ruida"));
        assert_eq!(&reopened, job.doc());
    }

    #[test]
    fn empty_sheet_import_keeps_its_profile_name_and_undo() {
        let mut job = Job::blank("Лицевая панель".into()).unwrap();
        job.apply(Change::Target(Target::Ruida)).unwrap();
        job.apply(Change::Bed([150., 120.])).unwrap();
        let original = job.doc().clone();
        let path = std::env::temp_dir().join(format!("photon-blank-{}.SVG", std::process::id()));
        assert!(insert_on_empty(Some(&job), Some(&path)));
        assert!(!insert_on_empty(Some(&job), Some(Path::new("copy.photon"))));
        assert!(!insert_on_empty(Some(&job), None));
        io::atomic_write_noclobber(&path,
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="80mm" viewBox="0 0 100 80"><line x1="20" y1="30" x2="50" y2="30"/></svg>"#,
        ).unwrap();
        let imported = Job::load(&path);
        std::fs::remove_file(&path).unwrap();
        job.insert_drawing(imported.unwrap()).unwrap();
        assert!(!insert_on_empty(Some(&job), Some(&path)));
        assert_eq!(job.doc().name, original.name);
        assert_eq!(job.doc().bed_mm, original.bed_mm);
        assert_eq!(job.target, Target::Ruida);
        assert!(!job.operation().unwrap().enabled && job.blocked);
        assert_eq!(job.outlines.len(), 1);
        job.apply(Change::Undo).unwrap();
        assert_eq!(job.doc(), &original);
        assert!(job.outlines.is_empty());
    }

    #[test]
    fn title_validation_and_filename_suggestion_do_not_turn_a_name_into_a_path() {
        assert!(Job::blank(" \t ".into()).is_err());
        assert!(Job::blank("а".repeat(257)).is_err());
        assert!(Job::blank("раз\nдва".into()).is_err());
        let filename = suggested_file("../../profile\\проект: A");
        assert!(!filename.contains(['/', '\\', ':']));
        assert!(filename.ends_with(".photon"));
    }
}
