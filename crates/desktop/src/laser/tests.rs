use super::*;
use photon_cam::model::PresetProvenance;
use std::{fs, path::PathBuf, sync::Arc};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "camcraft-photon-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(err) => panic!("test directory: {err}"),
            }
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn native_round_trip_and_rejected_write() {
    let dir = Scratch::new();
    let path = dir.path("draft.photon");
    let mut doc = demo::studio_demo();
    doc.operations[0].preset_provenance = Some(PresetProvenance {
        id: "original-preset".into(),
        revision: 3,
    });
    let mut job = Job::new(doc, false).unwrap();
    job.apply(Action::Target(Target::Ruida)).unwrap();
    job.save_copy(&path).unwrap();
    let reopened = Job::load(&path).unwrap();
    assert_eq!(job.doc(), reopened.doc());
    assert_eq!(reopened.target, Target::Ruida);
    assert!(!reopened.dirty());

    let original = fs::read(&path).unwrap();
    job.apply(Action::Speed(18.5)).unwrap();
    assert!(job.save_copy(&path).is_err());
    assert!(job.save_copy(&dir.path("wrong.svg")).is_err());
    assert!(!dir.path("wrong.svg").exists());
    assert_eq!(fs::read(&path).unwrap(), original);
    assert!(job.dirty());

    job.apply(Action::Undo).unwrap();
    assert!(!job.dirty());
    job.apply(Action::Redo).unwrap();
    assert!(job.dirty());
}

#[test]
fn edit_validation_provenance_and_undo() {
    let mut doc = demo::studio_demo();
    doc.operations[0].preset_provenance = Some(PresetProvenance {
        id: "original-preset".into(),
        revision: 3,
    });
    let mut job = Job::new(doc.clone(), false).unwrap();
    let id = doc.operations[0].id;

    assert!(job.apply(Action::Speed(f64::NAN)).is_err());
    assert!(job.apply(Action::Power(101.0)).is_err());
    assert!(job.apply(Action::Select(0)).is_err());
    assert_eq!(job.doc(), &doc);
    assert!(job.length_mm > 0.0 && job.seconds > 0.0);
    assert!(!job.can_undo() && !job.dirty());

    job.apply(Action::Speed(20.0)).unwrap();
    job.apply(Action::Power(40.0)).unwrap();
    assert!(job.dirty());
    assert!(job.doc().operations[0].preset_provenance.is_none());
    let stroke = job
        .strokes
        .iter()
        .find(|stroke| stroke.operation_id == id)
        .unwrap();
    assert_eq!(stroke.speed_mm_s, 20.0);
    assert_eq!(stroke.power_pct, 40.0);

    job.apply(Action::Undo).unwrap();
    job.apply(Action::Undo).unwrap();
    assert_eq!(job.doc(), &doc);
    assert!(!job.dirty() && job.can_redo());
    job.apply(Action::Redo).unwrap();
    assert!(job.dirty());
}

#[test]
fn operation_order_is_used_by_the_planner() {
    let mut job = Job::demo().unwrap();
    let first = job.doc().operations[0].id;
    let second = job.doc().operations[1].id;
    job.apply(Action::Move(-1)).unwrap();
    assert!(!job.can_undo());
    job.apply(Action::Move(1)).unwrap();
    assert_eq!(job.selected, Some(first));
    assert_eq!(job.doc().operations[1].id, first);
    assert_eq!(job.strokes[0].operation_id, second);
    job.apply(Action::Undo).unwrap();
    assert_eq!(job.strokes[0].operation_id, first);
}

#[test]
fn raster_target_refusal_is_undoable_and_keeps_preview() {
    let mut doc = Document::new("Растр");
    doc.objects.push(photon_cam::Object {
        id: 1,
        name: "Пиксели".into(),
        origin: [10.0, 10.0],
        size: [4.0, 2.0],
        shape: photon_cam::Shape::Raster {
            width: 4,
            height: 2,
            gray: Arc::new(vec![0, 0, 255, 0, 255, 255, 255, 0]),
        },
    });
    doc.operations.push(Operation {
        id: 2,
        object_id: 1,
        mode: Mode::Raster,
        speed_mm_s: 20.0,
        power_pct: 10.0,
        passes: 2,
        spacing_mm: 1.0,
        angle_deg: 0.0,
        enabled: true,
        preset_provenance: None,
    });
    let mut job = Job::new(doc, false).unwrap();
    assert!(!job.blocked, "{:?}", job.issues);
    assert_eq!(job.strokes.len(), 6);
    assert_eq!(job.length_mm, 8.0);
    assert!((job.seconds - 0.4).abs() < 1e-12);

    job.apply(Action::Target(Target::Ruida)).unwrap();
    assert!(job.blocked && job.issues.iter().any(|issue| issue.contains("растр")));
    assert_eq!(job.strokes.len(), 6);
    job.apply(Action::Undo).unwrap();
    assert!(!job.blocked && !job.dirty());
    job.apply(Action::Redo).unwrap();
    assert!(job.blocked && job.dirty());
}

#[test]
fn import_keeps_svg_coordinates_and_creates_a_draft() {
    let dir = Scratch::new();
    let path = dir.path("outline.SVG");
    fs::write(
        &path,
        br#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="80mm" viewBox="0 0 100 80"><line x1="20" y1="30" x2="50" y2="30"/></svg>"#,
    )
    .unwrap();
    let mut job = Job::load(&path).unwrap();
    assert!(job.dirty() && job.blocked);
    let obj = &job.doc().objects[0];
    assert_eq!(obj.origin, [20.0, 50.0]);
    assert_eq!(obj.size, [30.0, 0.0]);
    assert_eq!(job.doc().operations[0].object_id, obj.id);
    assert!(obj.name.contains("Черновик"));
    assert!(!job.outlines[0].lines.is_empty() && job.strokes.is_empty());
    assert!(job.apply(Action::Mode(Mode::Fill)).is_err());
    assert!(!job.can_undo());
    job.apply(Action::Mode(Mode::Cut)).unwrap();
    assert_eq!(job.doc().operations[0].mode, Mode::Cut);
    assert!(job.strokes.is_empty());
    job.apply(Action::Undo).unwrap();
    assert_eq!(job.doc().operations[0].mode, Mode::Engrave);
    job.apply(Action::Enable(true)).unwrap();
    assert!(!job.blocked, "{:?}", job.issues);
    assert_eq!(job.length_mm, 30.0);
}

#[test]
fn import_png_keeps_physical_pixel_pitch() {
    // Two grayscale pixels (black and white), pHYs = 1000 × 2000 px/m.
    let png: [u8; 89] = [
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 1, 8, 0,
        0, 0, 0, 209, 73, 32, 86, 0, 0, 0, 9, 112, 72, 89, 115, 0, 0, 3, 232, 0, 0, 7, 208, 1, 165,
        237, 70, 76, 0, 0, 0, 11, 73, 68, 65, 84, 120, 156, 99, 96, 248, 15, 0, 1, 2, 1, 0, 66,
        190, 188, 104, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];
    let dir = Scratch::new();
    let path = dir.path("pixels.png");
    fs::write(&path, png).unwrap();
    let mut job = Job::load(&path).unwrap();
    assert_eq!(job.doc().objects[0].size, [2.0, 0.5]);
    assert_eq!(job.doc().operations[0].spacing_mm, 0.5);
    assert_eq!(job.doc().operations[0].mode, Mode::Raster);
    job.apply(Action::Enable(true)).unwrap();
    assert!(!job.blocked, "{:?}", job.issues);
    assert_eq!(job.strokes[0].points, [[0.0, 0.25], [1.0, 0.25]]);
}
