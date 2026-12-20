//! Offline authoring backed by the local Photon editor, planner and preflight.

mod import;
#[cfg(test)]
mod tests;

use photon_cam::editor::Editor;
pub use photon_cam::preflight::Target;
use photon_cam::{
    Document, Error, Mode, Object, Operation, Shape, Stroke, demo, io, model, plan, preflight,
};
use std::path::Path;

#[derive(Clone, Copy, Debug)]
pub enum Primitive {
    Rectangle,
    Circle,
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Select(u64),
    Add(Primitive),
    Bounds { origin: [f64; 2], size: [f64; 2] },
    Target(Target),
    Bed([f64; 2]),
    SMax(u32),
    Mode(Mode),
    Enable(bool),
    Speed(f64),
    Power(f64),
    Passes(u16),
    Spacing(f64),
    Angle(f64),
    Move(i32),
    Undo,
    Redo,
}

pub struct Outline {
    pub object_id: u64,
    pub lines: Vec<Vec<[f64; 2]>>,
}

pub struct Job {
    pub selected: Option<u64>,
    pub target: Target,
    pub strokes: Vec<Stroke>,
    pub outlines: Vec<Outline>,
    pub issues: Vec<String>,
    pub blocked: bool,
    pub length_mm: f64,
    pub seconds: f64,
    editor: Editor,
    saved: Option<Document>,
}

impl Job {
    pub fn blank(name: String) -> Result<Self, String> {
        if name.trim().is_empty() {
            return Err("Укажите имя проекта Photon".into());
        }
        let mut doc = Document::new(name);
        doc.machine_target = Some("grbl".into());
        Self::new(doc, true)
    }

    pub fn demo() -> Result<Self, String> {
        Self::new(demo::studio_demo(), false)
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_ascii_lowercase);
        let (result, unsaved) = match extension.as_deref() {
            Some("photon") => (io::load_document(path), false),
            Some("svg") => (import::svg(path), true),
            Some("png") => (import::png(path), true),
            _ => return Err("Поддерживаются только файлы .photon, .svg и .png".into()),
        };
        Self::new(result.map_err(|e| e.to_string())?, unsaved)
    }

    fn new(doc: Document, unsaved: bool) -> Result<Self, String> {
        model::validate(&doc).map_err(|err| err.to_string())?;
        let mut job = Self {
            selected: doc.operations.first().map(|op| op.id),
            target: document_target(&doc),
            strokes: Vec::new(),
            outlines: Vec::new(),
            issues: Vec::new(),
            blocked: false,
            length_mm: 0.0,
            seconds: 0.0,
            saved: (!unsaved).then(|| doc.clone()),
            editor: Editor::new(doc),
        };
        job.refresh(true);
        Ok(job)
    }

    // Opening a drawing on an empty sheet inserts geometry, not a new project.
    pub fn insert_drawing(&mut self, drawing: Self) -> Result<(), String> {
        if !self.doc().objects.is_empty()
            || drawing.saved.is_some()
            || drawing.doc().objects.is_empty()
        {
            return Err("Для вставки нужен рисунок SVG или PNG и пустой стол".into());
        }
        let source = drawing.editor.doc;
        self.transaction(|doc| {
            doc.objects = source.objects;
            doc.operations = source.operations;
            Ok(())
        })?;
        self.selected = self.doc().operations.first().map(|op| op.id);
        self.refresh(true);
        Ok(())
    }

    pub fn doc(&self) -> &Document {
        &self.editor.doc
    }

    pub fn operation(&self) -> Option<&Operation> {
        let id = self.selected?;
        self.doc().operations.iter().find(|op| op.id == id)
    }

    pub fn dirty(&self) -> bool {
        self.editor.dirty
    }

    pub fn can_undo(&self) -> bool {
        self.editor.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.editor.can_redo()
    }

    fn transaction(
        &mut self,
        f: impl FnOnce(&mut Document) -> photon_cam::Result<()>,
    ) -> Result<(), String> {
        self.editor.apply(f).map_err(|err| err.to_string())
    }

    pub fn apply(&mut self, action: Action) -> Result<(), String> {
        let previous = self.doc().operations.len();
        match action {
            Action::Select(id) => {
                self.operation_index(id)?;
                self.selected = Some(id);
                return Ok(());
            }
            Action::Add(primitive) => self.transaction(|doc| add(doc, primitive))?,
            Action::Bounds { origin, size } => {
                let id = self.operation().ok_or("Выберите операцию")?.object_id;
                let obj = self.doc().object(id).ok_or("Нет объекта")?;
                if !matches!(obj.shape, Shape::Rect | Shape::Ellipse) {
                    return Err("Габариты доступны только для примитивов".into());
                }
                if (obj.origin, obj.size) == (origin, size) {
                    return Ok(());
                }
                self.transaction(|doc| {
                    let objects = &mut doc.objects;
                    let obj = objects
                        .iter_mut()
                        .find(|o| o.id == id)
                        .ok_or(Error::BadId(id))?;
                    obj.origin = origin;
                    obj.size = size;
                    Ok(())
                })?;
            }
            Action::Target(target) => {
                let key = match target {
                    Target::Grbl => "grbl",
                    Target::Ruida => "ruida",
                };
                if self.doc().machine_target.as_deref() == Some(key) {
                    return Ok(());
                }
                self.transaction(|doc| {
                    doc.machine_target = Some(key.into());
                    Ok(())
                })?;
            }
            Action::Bed(bed) if bed == self.doc().bed_mm => return Ok(()),
            Action::Bed(bed) => self
                .editor
                .set_profile(None, Some(bed), None)
                .map_err(|e| e.to_string())?,
            Action::SMax(_) if self.target != Target::Grbl => {
                return Err("Шкала $30 применяется только в профиле GRBL".into());
            }
            Action::SMax(s) if s == self.doc().s_max => return Ok(()),
            Action::SMax(s) => self
                .editor
                .set_profile(None, None, Some(s))
                .map_err(|e| e.to_string())?,
            Action::Undo | Action::Redo => {
                let changed = match action {
                    Action::Undo => self.editor.undo(),
                    _ => self.editor.redo(),
                };
                if !changed {
                    return Ok(());
                }
            }
            Action::Move(direction) => {
                if !(-1..=1).contains(&direction) {
                    return Err("Операцию можно переместить на одну позицию".into());
                }
                let id = self.selected.ok_or("Выберите операцию")?;
                self.editor
                    .reorder_operation(id, direction)
                    .map_err(|err| err.to_string())?;
            }
            edit => self.edit_operation(edit)?,
        }
        // Add and redo append objects. Prefer the first new operation.
        if let Some(op) = self.doc().operations.get(previous) {
            self.selected = Some(op.id);
        }
        self.refresh(matches!(
            action,
            Action::Add(_) | Action::Bounds { .. } | Action::Undo | Action::Redo
        ));
        Ok(())
    }

    pub fn save_copy(&mut self, path: &Path) -> Result<(), String> {
        if !path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("photon"))
        {
            return Err("Для копии укажите расширение .photon".into());
        }
        io::save_document_noclobber(self.doc(), path).map_err(|err| err.to_string())?;
        self.saved = Some(self.doc().clone());
        self.editor.dirty = false;
        Ok(())
    }

    fn operation_index(&self, id: u64) -> Result<usize, String> {
        self.doc()
            .operations
            .iter()
            .position(|op| op.id == id)
            .ok_or_else(|| Error::BadId(id).to_string())
    }

    fn edit_operation(&mut self, action: Action) -> Result<(), String> {
        let index = self.operation_index(self.selected.ok_or("Выберите операцию")?)?;
        let before = &self.doc().operations[index];
        let mut after = before.clone();
        edit(&mut after, action)?;
        if after == *before {
            return Ok(());
        }
        if !matches!(action, Action::Enable(_)) {
            after.preset_provenance = None;
        }
        self.transaction(|doc| {
            doc.operations[index] = after;
            Ok(())
        })
    }

    fn refresh(&mut self, geometry: bool) {
        if geometry {
            self.outlines = self.doc().objects.iter().map(outline).collect();
            if self.operation().is_none() {
                self.selected = self.doc().operations.last().map(|op| op.id);
            }
        }
        self.editor.dirty = self.saved.as_ref() != Some(self.doc());
        self.target = document_target(self.doc());
        let report = preflight::inspect(self.doc(), self.target);
        self.blocked = report.blocked();
        // A one-line summary must not hide a refusal behind an unrelated warning.
        let mut issues = report.issues;
        issues.sort_by_key(|i| i.severity == preflight::Severity::Warning);
        self.issues = issues.into_iter().map(|i| i.message).collect();
        self.length_mm = 0.0;
        self.seconds = 0.0;
        self.strokes.clear();
        let strokes = match plan::plan(self.doc()) {
            Ok(strokes) => strokes,
            Err(err) => {
                self.blocked = true;
                let message = err.to_string();
                if !self.issues.iter().any(|issue| issue.ends_with(&message)) {
                    self.issues.insert(0, message);
                }
                return;
            }
        };
        let (length_mm, seconds) = feed_metrics(&strokes);
        if length_mm.is_finite() && seconds.is_finite() {
            self.length_mm = length_mm;
            self.seconds = seconds;
            self.strokes = strokes;
        } else {
            self.blocked = true;
            self.issues
                .insert(0, "Длина или время вне числового диапазона".into());
        }
    }
}

// Place an editable primitive in a free cell. These are preview values, not a
// material recipe. The native editor validates the object and its operation together.
fn add(doc: &mut Document, primitive: Primitive) -> photon_cam::Result<()> {
    let id = doc.next_id();
    if id >= model::MAX_ID {
        return Err(Error::Limit("идентификаторов Photon"));
    }
    let [w, h] = doc.bed_mm;
    if w.min(h) < 1. {
        return Err(Error::OutOfRange(
            "для примитива нужен стол не меньше 1 × 1 мм",
        ));
    }
    let (dx, dy) = (70_f64.min(w / 2.), 50_f64.min(h / 2.));
    let (shape, name, size) = match primitive {
        Primitive::Rectangle => (Shape::Rect, "Прямоугольник", [dx * 6. / 7., dy * 0.8]),
        Primitive::Circle => (Shape::Ellipse, "Круг", [dx.min(dy) * 0.8; 2]),
    };
    let origin = (0..(h / dy) as u32)
        .flat_map(|row| {
            (0..(w / dx) as u32).map(move |col| {
                [
                    (f64::from(col) + 0.5) * dx - size[0] / 2.,
                    (f64::from(row) + 0.5) * dy - size[1] / 2.,
                ]
            })
        })
        .find(|p| {
            doc.objects.iter().all(|o| {
                (0..2).any(|i| p[i] > o.origin[i] + o.size[i] || p[i] + size[i] < o.origin[i])
            })
        })
        .ok_or_else(|| {
            Error::Format("Нет свободной ячейки. Переместите объекты или измените стол.".into())
        })?;
    // Object and operation IDs share a counter. Display numbers count only objects.
    let number = doc.objects.len().saturating_add(1);
    doc.objects.push(Object {
        id,
        name: format!("{name} №{number}"),
        origin,
        size,
        shape,
    });
    doc.operations.push(Operation {
        id: id + 1,
        object_id: id,
        mode: Mode::Engrave,
        speed_mm_s: 20.,
        power_pct: 10.,
        passes: 1,
        spacing_mm: 0.3,
        angle_deg: 0.,
        enabled: true,
        preset_provenance: None,
    });
    Ok(())
}

// Inactive geometry is a guide only; never feed it to the planner.
fn outline(obj: &Object) -> Outline {
    let lines = if matches!(obj.shape, Shape::Raster { .. }) {
        let [x, y] = obj.origin;
        let [w, h] = obj.size;
        vec![vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]]]
    } else {
        plan::outline_polylines(obj)
            .into_iter()
            .map(|(line, _)| line)
            .collect()
    };
    Outline {
        object_id: obj.id,
        lines,
    }
}

fn document_target(doc: &Document) -> Target {
    if doc.machine_target.as_deref() == Some("ruida") {
        Target::Ruida
    } else {
        Target::Grbl
    }
}

fn edit(op: &mut Operation, action: Action) -> Result<(), String> {
    match action {
        Action::Mode(mode) => op.mode = mode,
        Action::Enable(value) => op.enabled = value,
        Action::Speed(value) => op.speed_mm_s = value,
        Action::Power(value) => op.power_pct = value,
        Action::Passes(value) => op.passes = value,
        Action::Spacing(value) if matches!(op.mode, Mode::Fill | Mode::Raster) => {
            op.spacing_mm = value;
        }
        Action::Angle(value) if op.mode == Mode::Fill => op.angle_deg = value,
        Action::Spacing(_) => return Err("Шаг применяется к заливке и растру".into()),
        Action::Angle(_) => return Err("Угол применяется к заливке".into()),
        _ => return Err("Команда не задаёт параметр операции".into()),
    }
    Ok(())
}

fn feed_metrics(strokes: &[Stroke]) -> (f64, f64) {
    let mut length_mm = 0.0;
    let mut seconds = 0.0;
    for stroke in strokes {
        let distance: f64 = stroke
            .points
            .windows(2)
            .map(|pair| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]))
            .sum();
        length_mm += distance;
        seconds += distance / stroke.speed_mm_s;
    }
    (length_mm, seconds)
}
