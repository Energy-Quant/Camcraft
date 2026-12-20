//! Модель документа Photon: единицы, типы, валидация.
//!
//! Система координат документа: миллиметры, начало (0,0) в левом нижнем
//! углу стола, ось X вправо, ось Y вверх. Экранная ось Y нигде в модели
//! не используется.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Версия формата документа `.photon`.
pub const FORMAT_VERSION: u32 = 1;

// --- Ограничения ресурсов (проверяются до выделений и циклов) ---

/// Максимальный размер импортируемого файла (SVG/PNG), байт.
pub const MAX_IMPORT_BYTES: usize = 8 << 20;
/// Максимальный размер документа .photon (компактный JSON), байт.
pub const MAX_PROJECT_BYTES: usize = 96 << 20;
/// Максимальный размер входного файла (устаревшее имя — импорт).
pub const MAX_FILE_BYTES: usize = MAX_IMPORT_BYTES;
/// Предельный идентификатор (точное целое в f64/JSON).
pub const MAX_ID: u64 = (1u64 << 53) - 1;
/// Максимальная длина имени в байтах.
pub const MAX_NAME_BYTES: usize = 512;
/// Максимум объектов в документе.
pub const MAX_OBJECTS: usize = 2000;
/// Максимум операций в документе.
pub const MAX_OPERATIONS: usize = 4000;
/// Суммарный предел точек во всех штрихах плана с учётом проходов.
pub const MAX_STROKE_POINTS: usize = 250_000;
/// Максимум точек в одном контуре.
pub const MAX_CONTOUR_POINTS: usize = 50_000;
/// Суммарный предел точек контуров документа.
pub const MAX_DOC_POINTS: usize = 250_000;
/// Максимальный размер растра по одной стороне, px.
pub const MAX_RASTER_SIDE: u32 = 4096;
/// Максимальная площадь растра, px.
pub const MAX_RASTER_AREA: u64 = 16_000_000;
/// Максимум строк штриховки на одну операцию.
pub const MAX_FILL_ROWS: usize = 20_000;
/// Предел произведения «строки штриховки × рёбра» — защита от квадратичного взрыва.
pub const MAX_FILL_INTERSECTION_WORK: u64 = 8_000_000;
/// Глубина истории отмены.
pub const MAX_UNDO: usize = 100;
/// Максимальная сторона стола, мм.
pub const MAX_BED_MM: f64 = 5000.0;
/// Предел символов в экспорте G-кода через MCP.
pub const MAX_MCP_GRBL_CHARS: usize = 400_000;
/// Максимум ячеек в матрице материала.
pub const MAX_MATRIX_CELLS: usize = 400;
/// Максимум проходов одной операции.
pub const MAX_PASSES: u16 = 100;

/// Ошибка модели/планирования/ввода-вывода. Все сообщения на русском,
/// предназначены для показа пользователю или клиенту MCP.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("неверная версия документа: {0}, поддерживается {FORMAT_VERSION}")]
    Version(u32),
    #[error("нулевой или повторяющийся идентификатор: {0}")]
    BadId(u64),
    #[error("операция {op} ссылается на несуществующий объект {obj}")]
    DanglingRef { op: u64, obj: u64 },
    #[error("нечисловое или бесконечное значение: {0}")]
    NonFinite(&'static str),
    #[error("значение вне допустимого диапазона: {0}")]
    OutOfRange(&'static str),
    #[error("геометрия выходит за пределы стола: {0}")]
    OutOfBed(String),
    #[error("режим {mode} несовместим с формой объекта «{name}»")]
    ModeShapeMismatch { mode: &'static str, name: String },
    #[error("штриховка требует замкнутые контуры (объект «{0}»)")]
    FillOpenContour(String),
    #[error("пустая или вырожденная геометрия: {0}")]
    Degenerate(String),
    #[error("превышен лимит: {0}")]
    Limit(&'static str),
    #[error("ошибка чтения/записи: {0}")]
    Io(String),
    #[error("ошибка формата: {0}")]
    Format(String),
    #[error("файл уже существует: {0}")]
    AlreadyExists(String),
    #[error("недопустимый путь: {0}")]
    BadPath(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Документ Photon — источник истины. Скорость в мм/с, мощность в процентах,
/// геометрия в мм. Перевод в мм/мин и шкалу мощности контроллера выполняет
/// только постпроцессор.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Document {
    pub version: u32,
    pub name: String,
    pub bed_mm: [f64; 2],
    /// Максимальное значение шкалы мощности контроллера ($30 для GRBL).
    pub s_max: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine_profile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine_target: Option<String>,
    #[serde(default)]
    pub objects: Vec<Object>,
    #[serde(default)]
    pub operations: Vec<Operation>,
}

impl Document {
    pub fn new(name: impl Into<String>) -> Self {
        Document {
            version: FORMAT_VERSION,
            name: name.into(),
            bed_mm: [300.0, 200.0],
            s_max: 1000,
            machine_profile: None,
            machine_target: None,
            objects: Vec::new(),
            operations: Vec::new(),
        }
    }

    pub fn object(&self, id: u64) -> Option<&Object> {
        self.objects.iter().find(|o| o.id == id)
    }

    pub fn next_id(&self) -> u64 {
        self.objects
            .iter()
            .map(|o| o.id)
            .chain(self.operations.iter().map(|op| op.id))
            .max()
            .unwrap_or(0)
            + 1
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Object {
    pub id: u64,
    pub name: String,
    /// Левый нижний угол ограничивающего прямоугольника объекта, мм.
    pub origin: [f64; 2],
    /// Размер ограничивающего прямоугольника, мм. Нуль по оси допустим
    /// только для плоского по этой оси контура (например, вертикальная линия).
    pub size: [f64; 2],
    pub shape: Shape,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Shape {
    Rect,
    Ellipse,
    Path {
        contours: Vec<Contour>,
    },
    Raster {
        width: u32,
        height: u32,
        gray: std::sync::Arc<Vec<u8>>,
    },
}

/// Контур в локальных нормализованных координатах [0,1] объекта.
/// Несколько колец остаются объединёнными в одном объекте (например,
/// наружный контур и отверстие). Плоская координата нулевого размаха
/// нормализуется в 0 — горизонтальные и вертикальные линии сохраняются.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Contour {
    pub points: Vec<[f64; 2]>,
    pub closed: bool,
}

impl Contour {
    /// Нормализация точек из миллиметров в [0,1]; возвращает контур и
    /// (origin, size) ограничивающего прямоугольника в мм.
    pub fn normalize_from_mm(
        points: &[[f64; 2]],
        closed: bool,
    ) -> Result<(Contour, [f64; 2], [f64; 2])> {
        if points.len() < 2 {
            return Err(Error::Degenerate("контур короче двух точек".into()));
        }
        if points.len() > MAX_CONTOUR_POINTS {
            return Err(Error::Limit("точек в контуре"));
        }
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        for p in points {
            for ax in 0..2 {
                if !p[ax].is_finite() {
                    return Err(Error::NonFinite("точка контура"));
                }
                min[ax] = min[ax].min(p[ax]);
                max[ax] = max[ax].max(p[ax]);
            }
        }
        let span = [max[0] - min[0], max[1] - min[1]];
        let norm: Vec<[f64; 2]> = points
            .iter()
            .map(|p| {
                [
                    if span[0] > 0.0 {
                        (p[0] - min[0]) / span[0]
                    } else {
                        0.0
                    },
                    if span[1] > 0.0 {
                        (p[1] - min[1]) / span[1]
                    } else {
                        0.0
                    },
                ]
            })
            .collect();
        Ok((
            Contour {
                points: norm,
                closed,
            },
            min,
            span,
        ))
    }

    /// Развёртка нормализованного контура в миллиметры документа.
    pub fn to_mm(&self, origin: [f64; 2], size: [f64; 2]) -> Vec<[f64; 2]> {
        self.points
            .iter()
            .map(|p| [origin[0] + p[0] * size[0], origin[1] + p[1] * size[1]])
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Operation {
    pub id: u64,
    pub object_id: u64,
    pub mode: Mode,
    pub speed_mm_s: f64,
    pub power_pct: f64,
    pub passes: u16,
    /// Шаг штриховки/растра, мм.
    pub spacing_mm: f64,
    /// Угол штриховки, градусы против часовой от оси X.
    pub angle_deg: f64,
    pub enabled: bool,
    /// Идентификатор и ревизия последнего применённого режима.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset_provenance: Option<PresetProvenance>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PresetProvenance {
    pub id: String,
    pub revision: u32,
}

impl PresetProvenance {
    pub(crate) fn validate(&self) -> Result<()> {
        if self.id.is_empty()
            || self.id.len() > 64
            || !self
                .id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(Error::Format("недопустимый идентификатор режима".into()));
        }
        if self.revision == 0 {
            return Err(Error::OutOfRange(
                "ревизия режима должна быть положительной",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub enum Mode {
    Cut,
    Engrave,
    Fill,
    Raster,
}

impl Mode {
    pub fn ru(self) -> &'static str {
        match self {
            Mode::Cut => "Рез",
            Mode::Engrave => "Контур",
            Mode::Fill => "Штриховка",
            Mode::Raster => "Растр",
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Mode::Cut => "cut",
            Mode::Engrave => "engrave",
            Mode::Fill => "fill",
            Mode::Raster => "raster",
        }
    }
}

/// Готовый штрих плана: линия с постоянными скоростью и мощностью.
/// Координаты в мм документа. Холостые перемещения штрихами не являются.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Stroke {
    pub operation_id: u64,
    pub points: Vec<[f64; 2]>,
    pub speed_mm_s: f64,
    pub power_pct: f64,
}

pub(crate) fn check_name(name: &str) -> Result<()> {
    if name.len() > MAX_NAME_BYTES {
        return Err(Error::Limit("длины имени (512 байт)"));
    }
    if name.chars().any(|c| c.is_control()) {
        return Err(Error::Format("управляющие символы в имени".into()));
    }
    Ok(())
}

pub(crate) fn validate_machine_profile(profile: Option<&str>) -> Result<()> {
    if let Some(name) = profile {
        check_name(name)?;
        if name.is_empty() || name.trim() != name {
            return Err(Error::Format(
                "укажите имя профиля без крайних пробелов".into(),
            ));
        }
    }
    Ok(())
}

fn finite(v: f64) -> bool {
    v.is_finite()
}

/// Полная валидация документа. Любая транзакция и любая загрузка
/// завершаются этой проверкой; невалидный документ отвергается атомарно.
pub fn validate(doc: &Document) -> Result<()> {
    validate_indexed(doc).map(|_| ()).map_err(|err| err.error)
}

// Keep entity IDs with failures so a caller can navigate directly to the
// failing object or operation, even when names are duplicated.
pub(crate) struct LocatedError {
    pub(crate) error: Error,
    pub(crate) object_id: Option<u64>,
    pub(crate) operation_id: Option<u64>,
}

impl From<Error> for LocatedError {
    fn from(error: Error) -> Self {
        Self {
            error,
            object_id: None,
            operation_id: None,
        }
    }
}

impl LocatedError {
    fn at_object(error: Error, object_id: u64) -> Self {
        Self {
            object_id: Some(object_id),
            ..Self::from(error)
        }
    }

    pub(crate) fn at_operation(error: Error, op: &Operation) -> Self {
        Self {
            error,
            object_id: Some(op.object_id),
            operation_id: Some(op.id),
        }
    }
}

pub(crate) fn validate_indexed(
    doc: &Document,
) -> std::result::Result<HashMap<u64, &Object>, LocatedError> {
    if doc.version != FORMAT_VERSION {
        return Err(Error::Version(doc.version).into());
    }
    for ax in 0..2 {
        if !finite(doc.bed_mm[ax]) {
            return Err(Error::NonFinite("размер стола").into());
        }
        if doc.bed_mm[ax] <= 0.0 || doc.bed_mm[ax] > MAX_BED_MM {
            return Err(Error::OutOfRange("размер стола").into());
        }
    }
    if doc.s_max == 0 {
        return Err(Error::OutOfRange("s_max должен быть положительным").into());
    }
    if doc.objects.len() > MAX_OBJECTS {
        return Err(Error::Limit("объектов в документе").into());
    }
    if doc.operations.len() > MAX_OPERATIONS {
        return Err(Error::Limit("операций в документе").into());
    }

    let mut objects = HashMap::with_capacity(doc.objects.len());
    let mut open_paths = HashSet::new();
    let mut total_pts = 0usize;
    let mut total_pixels = 0u64;
    check_name(&doc.name)?;
    validate_machine_profile(doc.machine_profile.as_deref())?;
    if !matches!(doc.machine_target.as_deref(), None | Some("grbl" | "ruida")) {
        return Err(Error::Format("тип экспорта профиля должен быть grbl или ruida".into()).into());
    }
    for obj in &doc.objects {
        let locate = |error| LocatedError::at_object(error, obj.id);
        if obj.id == 0 || obj.id > MAX_ID || objects.insert(obj.id, obj).is_some() {
            return Err(locate(Error::BadId(obj.id)));
        }
        check_name(&obj.name).map_err(locate)?;
        validate_object(obj, doc.bed_mm).map_err(locate)?;
        match &obj.shape {
            Shape::Path { contours } => {
                let mut has_open_contour = false;
                for c in contours {
                    total_pts += c.points.len();
                    has_open_contour |= !c.closed;
                }
                if has_open_contour {
                    open_paths.insert(obj.id);
                }
            }
            Shape::Raster { width, height, .. } => {
                total_pixels += u64::from(*width) * u64::from(*height);
                if total_pixels > MAX_RASTER_AREA {
                    return Err(locate(Error::Limit("суммарных пикселей растров документа")));
                }
            }
            _ => {}
        }
    }
    if total_pts > MAX_DOC_POINTS {
        return Err(Error::Limit("точек контуров документа").into());
    }

    let mut op_ids = HashSet::with_capacity(doc.operations.len());
    for op in &doc.operations {
        let locate = |error| LocatedError::at_operation(error, op);
        if op.id == 0 || op.id > MAX_ID || objects.contains_key(&op.id) || !op_ids.insert(op.id) {
            return Err(locate(Error::BadId(op.id)));
        }
        let obj = objects.get(&op.object_id).ok_or_else(|| {
            locate(Error::DanglingRef {
                op: op.id,
                obj: op.object_id,
            })
        })?;
        validate_operation(op, obj, open_paths.contains(&obj.id)).map_err(locate)?;
    }
    Ok(objects)
}

fn validate_object(obj: &Object, bed: [f64; 2]) -> Result<()> {
    for ax in 0..2 {
        if !finite(obj.origin[ax]) || !finite(obj.size[ax]) {
            return Err(Error::NonFinite("origin/size объекта"));
        }
        if obj.size[ax] < 0.0 {
            return Err(Error::OutOfRange("отрицательный размер объекта"));
        }
    }
    let flat = match &obj.shape {
        Shape::Path { contours } => {
            let mut flat = [true, true];
            for c in contours {
                for p in &c.points {
                    for ax in 0..2 {
                        if !finite(p[ax]) {
                            return Err(Error::NonFinite("точка контура"));
                        }
                        if p[ax] < -1e-9 || p[ax] > 1.0 + 1e-9 {
                            return Err(Error::OutOfRange("нормализованная точка вне [0,1]"));
                        }
                        if p[ax].abs() > 1e-9 {
                            flat[ax] = false;
                        }
                    }
                }
            }
            flat
        }
        _ => [false, false],
    };
    for (ax, f) in flat.iter().enumerate() {
        if obj.size[ax] == 0.0 && !f {
            return Err(Error::OutOfRange("нулевой размер неплоского объекта"));
        }
    }
    if obj.size[0] == 0.0 && obj.size[1] == 0.0 {
        return Err(Error::Degenerate(format!(
            "объект «{}» нулевого размера",
            obj.name
        )));
    }
    let x1 = obj.origin[0] + obj.size[0];
    let y1 = obj.origin[1] + obj.size[1];
    let eps = 1e-6;
    if obj.origin[0] < -eps || obj.origin[1] < -eps || x1 > bed[0] + eps || y1 > bed[1] + eps {
        return Err(Error::OutOfBed(format!(
            "объект «{}» [{}..{} × {}..{}] при столе {}×{} мм",
            obj.name, obj.origin[0], x1, obj.origin[1], y1, bed[0], bed[1]
        )));
    }
    match &obj.shape {
        Shape::Rect | Shape::Ellipse => {
            if obj.size[0] <= 0.0 || obj.size[1] <= 0.0 {
                return Err(Error::Degenerate(format!(
                    "объект «{}» требует положительные размеры",
                    obj.name
                )));
            }
        }
        Shape::Path { contours } => {
            if contours.is_empty() {
                return Err(Error::Degenerate(format!(
                    "объект «{}» без контуров",
                    obj.name
                )));
            }
            for c in contours {
                let need = if c.closed { 3 } else { 2 };
                if c.points.len() < need {
                    return Err(Error::Degenerate(format!(
                        "контур объекта «{}» короче {} точек",
                        obj.name, need
                    )));
                }
                if c.points.len() > MAX_CONTOUR_POINTS {
                    return Err(Error::Limit("точек в контуре"));
                }
            }
        }
        Shape::Raster {
            width,
            height,
            gray,
        } => {
            if *width == 0 || *height == 0 {
                return Err(Error::Degenerate("растр нулевого размера".into()));
            }
            if *width > MAX_RASTER_SIDE || *height > MAX_RASTER_SIDE {
                return Err(Error::Limit("стороны растра"));
            }
            if u64::from(*width) * u64::from(*height) > MAX_RASTER_AREA {
                return Err(Error::Limit("площади растра"));
            }
            if gray.len() != (*width as usize) * (*height as usize) {
                return Err(Error::Format(format!(
                    "растр: {} байт при {}×{}",
                    gray.len(),
                    width,
                    height
                )));
            }
        }
    }
    Ok(())
}

fn validate_operation(op: &Operation, obj: &Object, has_open_contour: bool) -> Result<()> {
    validate_laser_settings(op.speed_mm_s, op.power_pct, op.passes)?;
    for (v, what) in [(op.spacing_mm, "шаг"), (op.angle_deg, "угол")] {
        if !finite(v) {
            return Err(Error::NonFinite(what));
        }
    }
    if let Some(source) = &op.preset_provenance {
        source.validate()?;
    }
    let is_raster_obj = matches!(obj.shape, Shape::Raster { .. });
    match op.mode {
        Mode::Raster => {
            if !is_raster_obj {
                return Err(Error::ModeShapeMismatch {
                    mode: "raster",
                    name: obj.name.clone(),
                });
            }
            if op.spacing_mm <= 0.0 {
                return Err(Error::OutOfRange("шаг растра должен быть положительным"));
            }
        }
        Mode::Fill => {
            if is_raster_obj {
                return Err(Error::ModeShapeMismatch {
                    mode: "fill",
                    name: obj.name.clone(),
                });
            }
            if op.spacing_mm <= 0.0 {
                return Err(Error::OutOfRange("шаг штриховки должен быть положительным"));
            }
            // штриховка открытого контура отвергается ещё при валидации,
            // а не только в планировщике
            if has_open_contour {
                return Err(Error::FillOpenContour(obj.name.clone()));
            }
        }
        Mode::Cut | Mode::Engrave => {
            if is_raster_obj {
                return Err(Error::ModeShapeMismatch {
                    mode: op.mode.tag(),
                    name: obj.name.clone(),
                });
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_laser_settings(speed_mm_s: f64, power_pct: f64, passes: u16) -> Result<()> {
    for (value, label) in [(speed_mm_s, "скорость"), (power_pct, "мощность")] {
        if !finite(value) {
            return Err(Error::NonFinite(label));
        }
    }
    if speed_mm_s <= 0.0 || speed_mm_s > 1000.0 {
        return Err(Error::OutOfRange("скорость 0..1000 мм/с"));
    }
    if !(0.0..=100.0).contains(&power_pct) {
        return Err(Error::OutOfRange("мощность 0..100 %"));
    }
    if passes == 0 || passes > MAX_PASSES {
        return Err(Error::OutOfRange("проходы 1..100"));
    }
    Ok(())
}
