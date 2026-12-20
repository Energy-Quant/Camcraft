//! Планировщик: документ -> упорядоченные штрихи.
//!
//! Порядок штрихов — явный порядок операций документа, без скрытой
//! оптимизации перемещений. Предпросмотр и экспорт потребляют один и тот
//! же план. Эллипс полигонизуется с хордовым допуском [`CHORD_TOL_MM`]
//! (документированное приближение); штриховка — scanline с полуоткрытым
//! правилом рёбер и even-odd спариванием интервалов по всем кольцам.

use crate::model::*;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Хордовый допуск полигонизации эллипса, мм.
pub const CHORD_TOL_MM: f64 = 0.05;
const MIN_ELLIPSE_SEGMENTS: usize = 32;
const MAX_ELLIPSE_SEGMENTS: usize = 720;
// Только чистый белый (255) — холостой пропуск; всё темнее жжётся
// с масштабированной мощностью.
const WHITE: u8 = 255;

/// Полигоны объекта в мм: один или несколько контуров с флагом замкнутости.
pub fn outline_polylines(obj: &Object) -> Vec<(Vec<[f64; 2]>, bool)> {
    match &obj.shape {
        Shape::Rect => {
            let [x, y] = obj.origin;
            let [w, h] = obj.size;
            vec![(
                vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]],
                true,
            )]
        }
        Shape::Ellipse => {
            let rx = obj.size[0] / 2.0;
            let ry = obj.size[1] / 2.0;
            let cx = obj.origin[0] + rx;
            let cy = obj.origin[1] + ry;
            let r = rx.max(ry).max(1e-9);
            // n из хордового допуска: sagitta r(1-cos(pi/n)) <= tol
            let cos_arg = (1.0 - CHORD_TOL_MM / r).clamp(-1.0, 1.0);
            let mut n = (std::f64::consts::PI / cos_arg.acos()).ceil() as usize;
            n = n.clamp(MIN_ELLIPSE_SEGMENTS, MAX_ELLIPSE_SEGMENTS);
            let mut pts: Vec<[f64; 2]> = (0..=n)
                .map(|i| {
                    let t = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
                    [cx + rx * t.cos(), cy + ry * t.sin()]
                })
                .collect();
            // замыкаем точно в начальную точку
            if let Some(first) = pts.first().copied()
                && let Some(last) = pts.last_mut()
            {
                *last = first;
            }
            vec![(pts, true)]
        }
        Shape::Path { contours } => contours
            .iter()
            .map(|c| {
                let mut pts = c.to_mm(obj.origin, obj.size);
                if c.closed
                    && let Some(first) = pts.first().copied()
                    && pts.last() != Some(&first)
                {
                    pts.push(first);
                }
                (pts, c.closed)
            })
            .collect(),
        Shape::Raster { .. } => Vec::new(),
    }
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    dx * dx + dy * dy
}

/// Минимальная длина сегмента, мм; короче — вырождение, сегмент пропускается.
pub const MIN_SEGMENT_MM: f64 = 1e-6;

/// Штрихи одной операции (без умножения на проходы).
fn strokes_for_operation(
    obj: &Object,
    op: &Operation,
    pts_budget: usize,
    work_left: &mut u64,
) -> Result<Vec<Stroke>> {
    let mk = |points: Vec<[f64; 2]>| Stroke {
        operation_id: op.id,
        points,
        speed_mm_s: op.speed_mm_s,
        power_pct: op.power_pct,
    };
    match op.mode {
        Mode::Cut | Mode::Engrave => {
            let mut out = Vec::new();
            for (pts, closed) in outline_polylines(obj) {
                if pts.len() < 2 {
                    continue;
                }
                // сшиваем почти нулевые сегменты, не роняя геометрию молча:
                // короткие сегменты сохраняются, но полностью вырожденный
                // контур (нулевая длина) — ошибка, а не тихое исчезновение
                let len: f64 = pts.windows(2).map(|w| dist2(w[0], w[1]).sqrt()).sum();
                if len < MIN_SEGMENT_MM {
                    return Err(Error::Degenerate(format!(
                        "контур объекта «{}» нулевой длины",
                        obj.name
                    )));
                }
                let _ = closed;
                out.push(mk(pts));
            }
            if out.is_empty() {
                return Err(Error::Degenerate(format!(
                    "объект «{}» не даёт контура",
                    obj.name
                )));
            }
            Ok(out)
        }
        Mode::Fill => fill_strokes(obj, op, pts_budget, work_left)
            .map(|rows| rows.into_iter().map(mk).collect()),
        Mode::Raster => raster_strokes_powered(obj, op, pts_budget, work_left).map(|rows| {
            rows.into_iter()
                .map(|(points, power)| Stroke {
                    operation_id: op.id,
                    points,
                    speed_mm_s: op.speed_mm_s,
                    power_pct: power,
                })
                .collect()
        }),
    }
}

/// Scanline-штриховка: поворот в систему штриховки, полуоткрытое правило
/// рёбер, even-odd спаривание по всем кольцам, чередование направления.
/// Каждый интервал — отдельный штрих (без хода под лучом).
fn fill_strokes(
    obj: &Object,
    op: &Operation,
    pts_budget: usize,
    work_left: &mut u64,
) -> Result<Vec<Vec<[f64; 2]>>> {
    let polys = outline_polylines(obj);
    if polys.is_empty() {
        return Err(Error::Degenerate(format!(
            "объект «{}» без геометрии",
            obj.name
        )));
    }
    for (_, closed) in &polys {
        if !closed {
            return Err(Error::FillOpenContour(obj.name.clone()));
        }
    }
    let spacing = op.spacing_mm;
    if spacing <= 0.0 {
        return Err(Error::OutOfRange("шаг штриховки должен быть положительным"));
    }

    let ang = op.angle_deg.to_radians();
    let (ca, sa) = (ang.cos(), ang.sin());
    // поворот в систему штриховки (строки горизонтальны)
    let rot = |p: [f64; 2]| -> [f64; 2] { [p[0] * ca + p[1] * sa, -p[0] * sa + p[1] * ca] };

    let mut rings: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    let mut edges = 0u64;
    for (pts, _) in &polys {
        let r: Vec<[f64; 2]> = pts.iter().map(|p| rot(*p)).collect();
        for p in &r {
            ymin = ymin.min(p[1]);
            ymax = ymax.max(p[1]);
        }
        edges += r.len().saturating_sub(1) as u64;
        rings.push(r);
    }
    if ymax.partial_cmp(&ymin) != Some(std::cmp::Ordering::Greater) {
        return Err(Error::Degenerate(format!(
            "штриховка объекта «{}» нулевой высоты",
            obj.name
        )));
    }

    // число строк — целое, без накопления погрешности while += step
    let span = ymax - ymin;
    let ratio = span / spacing;
    if !ratio.is_finite() || ratio >= MAX_FILL_ROWS as f64 {
        return Err(Error::Limit("строк штриховки (шаг слишком мелкий)"));
    }
    let single_centered = span < spacing;
    let rows = if single_centered {
        1
    } else {
        ratio.floor() as usize + 1
    };
    let work = rows as u64 * edges;
    if work > MAX_FILL_INTERSECTION_WORK || work > *work_left {
        return Err(Error::Limit("работы пересечений штриховки"));
    }
    *work_left -= work;

    let unrot = |p: [f64; 2]| -> [f64; 2] { [p[0] * ca - p[1] * sa, p[0] * sa + p[1] * ca] };
    let mut out = Vec::new();
    for row in 0..rows {
        let y = if single_centered {
            (ymin + ymax) / 2.0
        } else {
            ymin + spacing / 2.0 + row as f64 * spacing
        };
        if y > ymax {
            break;
        }
        // пересечения строки со всеми кольцами: полуоткрытое правило —
        // касательные (горизонтальные рёбра и вершины-экстремумы) не дают
        // вырожденных двойных пересечений
        let mut xs: Vec<f64> = Vec::new();
        for ring in &rings {
            for w in ring.windows(2) {
                let (a, b) = (w[0], w[1]);
                if (a[1] <= y && y < b[1]) || (b[1] <= y && y < a[1]) {
                    let t = (y - a[1]) / (b[1] - a[1]);
                    xs.push(a[0] + t * (b[0] - a[0]));
                }
            }
        }
        if xs.len() < 2 {
            continue;
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        // even-odd спаривание
        let mut intervals: Vec<(f64, f64)> = Vec::new();
        let mut i = 0;
        while i + 1 < xs.len() {
            let (x0, x1) = (xs[i], xs[i + 1]);
            if x1 - x0 > MIN_SEGMENT_MM {
                intervals.push((x0, x1));
            }
            i += 2;
        }
        // чередование направления строк (bidirectional)
        if row % 2 == 1 {
            intervals.reverse();
        }
        for (x0, x1) in intervals {
            if out.len() * 2 + 2 > pts_budget {
                return Err(Error::Limit(
                    "точек штриховки: слишком мелкая геометрия для бюджета плана",
                ));
            }
            let (a, b) = if row % 2 == 1 { (x1, x0) } else { (x0, x1) };
            out.push(vec![unrot([a, y]), unrot([b, y])]);
        }
    }
    if out.is_empty() {
        return Err(Error::Degenerate(format!(
            "штриховка объекта «{}» не дала строк",
            obj.name
        )));
    }
    Ok(out)
}

/// Растровые штрихи вместе с мощностью каждой серии.
fn raster_strokes_powered(
    obj: &Object,
    op: &Operation,
    pts_budget: usize,
    work_left: &mut u64,
) -> Result<Vec<(Vec<[f64; 2]>, f64)>> {
    let Shape::Raster {
        width,
        height,
        gray,
    } = &obj.shape
    else {
        return Err(Error::ModeShapeMismatch {
            mode: "raster",
            name: obj.name.clone(),
        });
    };
    let (w, h) = (*width as usize, *height as usize);
    let spacing = op.spacing_mm.max(1e-9);
    let px_h = obj.size[1] / h as f64;
    let row_stride = (spacing / px_h).round().max(1.0) as usize;
    let rows = h.div_ceil(row_stride);
    if rows > MAX_FILL_ROWS {
        return Err(Error::Limit("строк растра"));
    }
    let work = rows as u64 * w as u64;
    if work > MAX_FILL_INTERSECTION_WORK || work > *work_left {
        return Err(Error::Limit("работы растра"));
    }
    *work_left -= work;
    let px_w = obj.size[0] / w as f64;
    let mut out = Vec::new();
    for row in 0..rows {
        let py = row * row_stride;
        if py >= h {
            break;
        }
        let y = obj.origin[1] + obj.size[1] - (py as f64 + 0.5) * px_h;
        let mut col = 0usize;
        let mut runs: Vec<(usize, usize, u8)> = Vec::new();
        while col < w {
            let g = gray[py * w + col];
            if g == WHITE {
                col += 1;
                continue;
            }
            let start = col;
            while col < w && gray[py * w + col] == g {
                col += 1;
            }
            runs.push((start, col, g));
        }
        let odd = row % 2 == 1;
        if odd {
            runs.reverse();
        }
        for (x0, x1, g) in runs {
            let xa = obj.origin[0] + x0 as f64 * px_w;
            let xb = obj.origin[0] + x1 as f64 * px_w;
            let power = op.power_pct * (255.0 - g as f64) / 255.0;
            if power > 0.0 {
                if xb - xa <= MIN_SEGMENT_MM {
                    return Err(Error::Degenerate(format!(
                        "серия растра «{}» уже разрешения представления — укрупните пиксели или размер",
                        obj.name
                    )));
                }
                if out.len() * 2 + 2 > pts_budget {
                    return Err(Error::Limit(
                        "точек растра: слишком мелкая геометрия для бюджета плана",
                    ));
                }
                let (a, b) = if odd {
                    ([xb, y], [xa, y])
                } else {
                    ([xa, y], [xb, y])
                };
                out.push((vec![a, b], power));
            }
        }
    }
    Ok(out)
}

/// План документа: штрихи в явном порядке операций, проходы повторяют
/// штрихи операции. Общее число точек ограничено заранее.
pub fn plan(doc: &Document) -> Result<Vec<Stroke>> {
    let objects = validate_indexed(doc).map_err(|err| err.error)?;
    plan_validated(doc, &objects).map_err(|err| err.error)
}

pub(crate) fn plan_validated(
    doc: &Document,
    objects: &HashMap<u64, &Object>,
) -> std::result::Result<Vec<Stroke>, LocatedError> {
    let mut out: Vec<Stroke> = Vec::new();
    let mut budget = MAX_STROKE_POINTS;
    let mut work_left = MAX_FILL_INTERSECTION_WORK;
    for op in doc.operations.iter().filter(|o| o.enabled) {
        // нулевая мощность не даёт жжёных штрихов ни в плане, ни в экспорте
        if op.power_pct <= 0.0 {
            continue;
        }
        let per_pass = budget / usize::from(op.passes.max(1));
        let locate = |error| LocatedError::at_operation(error, op);
        let strokes = strokes_for_operation(objects[&op.object_id], op, per_pass, &mut work_left)
            .map_err(locate)?;
        let pts: usize = strokes.iter().map(|s| s.points.len()).sum();
        let total = pts.saturating_mul(op.passes as usize);
        if total > budget {
            return Err(locate(Error::Limit(
                "точек штрихов плана с учётом проходов",
            )));
        }
        budget -= total;
        for _pass in 0..op.passes {
            out.extend(strokes.iter().cloned());
        }
    }
    Ok(out)
}

/// Спецификация матрицы испытаний материала: декартово произведение
/// скоростей и мощностей, X — колонки мощности, Y — строки скорости снизу вверх.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MatrixSpec {
    pub origin: [f64; 2],
    pub cell_mm: f64,
    pub gap_mm: f64,
    pub speeds_mm_s: Vec<f64>,
    pub powers_pct: Vec<f64>,
    pub mode: Mode,
}

pub fn validate_matrix(spec: &MatrixSpec) -> Result<()> {
    if spec.mode == Mode::Raster {
        return Err(Error::OutOfRange(
            "матрица поддерживает только рез/контур/штриховку",
        ));
    }
    for (v, what) in [
        (spec.cell_mm, "размер ячейки"),
        (spec.gap_mm, "зазор"),
        (spec.origin[0], "начало x"),
        (spec.origin[1], "начало y"),
    ] {
        if !v.is_finite() {
            return Err(Error::NonFinite(what));
        }
    }
    if spec.cell_mm <= 0.0 || spec.gap_mm < 0.0 {
        return Err(Error::OutOfRange("ячейка/зазор матрицы"));
    }
    if spec.speeds_mm_s.is_empty() || spec.powers_pct.is_empty() {
        return Err(Error::Degenerate(
            "пустые списки скоростей/мощностей".into(),
        ));
    }
    let cells = spec
        .speeds_mm_s
        .len()
        .checked_mul(spec.powers_pct.len())
        .ok_or(Error::Limit("ячеек матрицы"))?;
    if cells > MAX_MATRIX_CELLS {
        return Err(Error::Limit("ячеек матрицы"));
    }
    let check_list = |list: &[f64], lo: f64, hi: f64, what: &'static str| -> Result<()> {
        for (i, v) in list.iter().enumerate() {
            if !v.is_finite() {
                return Err(Error::NonFinite(what));
            }
            if *v < lo || *v > hi {
                return Err(Error::OutOfRange(what));
            }
            if i > 0 && *v <= list[i - 1] {
                return Err(Error::OutOfRange(
                    "списки матрицы должны быть строго возрастающими и без повторов",
                ));
            }
        }
        Ok(())
    };
    // скорость строго положительна: нулевая скорость — не режим испытания
    check_list(
        &spec.speeds_mm_s,
        f64::MIN_POSITIVE,
        1000.0,
        "скорости матрицы",
    )?;
    check_list(&spec.powers_pct, 0.0, 100.0, "мощности матрицы")?;
    Ok(())
}

/// Чистая генерация объектов и операций матрицы с идентификаторами от
/// `first_id`. Проверка вписывания в стол выполняется здесь же — матрица
/// либо помещается целиком, либо отвергается (без обрезки).
pub fn generate_matrix(
    spec: &MatrixSpec,
    first_id: u64,
    bed: [f64; 2],
) -> Result<(Vec<Object>, Vec<Operation>)> {
    validate_matrix(spec)?;
    let cols = spec.powers_pct.len();
    let rows = spec.speeds_mm_s.len();
    let pitch = spec.cell_mm + spec.gap_mm;
    let w = cols as f64 * pitch - spec.gap_mm;
    let h = rows as f64 * pitch - spec.gap_mm;
    let eps = 1e-9;
    if spec.origin[0] < -eps
        || spec.origin[1] < -eps
        || spec.origin[0] + w > bed[0] + eps
        || spec.origin[1] + h > bed[1] + eps
    {
        return Err(Error::OutOfBed(format!(
            "матрица {}×{} мм из ({}, {}) не помещается в стол {}×{} мм",
            w, h, spec.origin[0], spec.origin[1], bed[0], bed[1]
        )));
    }
    let mut id = first_id;
    let mut objects = Vec::new();
    let mut operations = Vec::new();
    for (row, speed) in spec.speeds_mm_s.iter().enumerate() {
        for (col, power) in spec.powers_pct.iter().enumerate() {
            let x = spec.origin[0] + col as f64 * pitch;
            let y = spec.origin[1] + row as f64 * pitch;
            let obj_id = id;
            id += 1;
            let op_id = id;
            id += 1;
            objects.push(Object {
                id: obj_id,
                name: format!(
                    "Ячейка c{}r{} · {} мм/с · {}%",
                    col + 1,
                    row + 1,
                    fmt_num(*speed),
                    fmt_num(*power)
                ),
                origin: [x, y],
                size: [spec.cell_mm, spec.cell_mm],
                shape: Shape::Rect,
            });
            operations.push(Operation {
                id: op_id,
                object_id: obj_id,
                mode: spec.mode,
                speed_mm_s: *speed,
                power_pct: *power,
                passes: 1,
                spacing_mm: 0.3,
                angle_deg: 0.0,
                enabled: true,
                preset_provenance: None,
            });
        }
    }
    Ok((objects, operations))
}

/// Легенда матрицы в CSV: колонка=мощность, строка=скорость, координаты, имя.
pub fn matrix_csv(spec: &MatrixSpec) -> Result<String> {
    validate_matrix(spec)?;
    let pitch = spec.cell_mm + spec.gap_mm;
    let mut out = String::from("column,row,power_pct,speed_mm_s,x_mm,y_mm\n");
    for (row, speed) in spec.speeds_mm_s.iter().enumerate() {
        for (col, power) in spec.powers_pct.iter().enumerate() {
            out.push_str(&format!(
                "{},{},{},{},{},{}\n",
                col + 1,
                row + 1,
                fmt_num(*power),
                fmt_num(*speed),
                fmt_num(spec.origin[0] + col as f64 * pitch),
                fmt_num(spec.origin[1] + row as f64 * pitch)
            ));
        }
    }
    Ok(out)
}

/// Компактное число без хвостовых нулей.
pub fn fmt_num(v: f64) -> String {
    let s = format!("{:.3}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-" {
        "0".into()
    } else {
        s.into()
    }
}
