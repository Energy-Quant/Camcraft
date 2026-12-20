//! Строгий импорт ограниченного подмножества SVG.
//!
//! Принимается (и только это):
//! - `<svg>` с `width`/`height` в мм или px (px при 96 dpi); иные единицы —
//!   отказ. `viewBox` только с нулевым началом и с тем же соотношением
//!   сторон, что и ширина/высота; неоднородное масштабирование и
//!   `preserveAspectRatio="none"/slice` — отказ.
//! - Элементы `rect` (без скругления), `line`, `circle`, `ellipse`,
//!   `polygon`, `polyline`, `path` с командами M/L/H/V/Z/C/S/Q/T
//!   (включая относительные и составные); эллиптические дуги `A` — отказ.
//!   Кривые полигонизуются с хордовым допуском 0.05 мм.
//! - `g` только как прозрачная группа: атрибуты `transform` отвергаются
//!   везде, как и `display`, `visibility`, `opacity`, `style`, `class`,
//!   `clip-path`, `mask`, `filter`, ссылки `href`/`url()` и внешние ресурсы.
//!
//! Координата Y переворачивается один раз относительно высоты документа SVG.
//! Импорт — только геометрия: стили заливки/обводки осознанно игнорируются,
//! это не перенос операций чужого проекта.

use crate::model::*;
use kurbo::BezPath;

const PX_PER_MM: f64 = 96.0 / 25.4;
const FLATTEN_TOL_MM: f64 = 0.05;

/// Черновик объекта без id: редактор присваивает идентификаторы.
#[derive(Debug, Clone)]
pub struct Draft {
    pub name: String,
    pub origin: [f64; 2],
    pub size: [f64; 2],
    pub shape: Shape,
}

fn err<T>(msg: impl Into<String>) -> Result<T> {
    Err(Error::Format(format!("SVG: {}", msg.into())))
}

fn parse_len(s: &str) -> Result<(f64, f64)> {
    // возвращает (значение в мм, значение в px)
    let s = s.trim();
    let num = |v: &str| -> Result<f64> {
        v.parse::<f64>()
            .map_err(|_| Error::Format(format!("SVG: не число «{v}»")))
            .and_then(|x| {
                if x.is_finite() && x > 0.0 {
                    Ok(x)
                } else {
                    Err(Error::Format(format!("SVG: недопустимая величина «{v}»")))
                }
            })
    };
    if let Some(v) = s.strip_suffix("mm") {
        let x = num(v)?;
        Ok((x, x * PX_PER_MM))
    } else if let Some(v) = s.strip_suffix("px") {
        let x = num(v)?;
        Ok((x / PX_PER_MM, x))
    } else if s
        .chars()
        .last()
        .is_some_and(|c| c.is_ascii_digit() || c == '.')
    {
        let x = num(s)?;
        Ok((x / PX_PER_MM, x))
    } else {
        err(format!(
            "единицы «{s}» не поддерживаются (только мм или px)"
        ))
    }
}

const REJECTED_ATTRS: &[&str] = &[
    "transform",
    "display",
    "visibility",
    "opacity",
    "style",
    "class",
    "clip-path",
    "mask",
    "filter",
    "href",
    "xlink:href",
    "font-size",
    "font-family",
];

fn check_attrs(node: &roxmltree::Node, extra_allowed: &[&str]) -> Result<()> {
    for attr in node.attributes() {
        let name = attr.name();
        if REJECTED_ATTRS.contains(&name) {
            return err(format!("атрибут «{name}» не поддерживается"));
        }
        if attr.value().contains("url(") {
            return err(format!("ссылка url() в «{name}» не поддерживается"));
        }
        let common = [
            "id",
            "fill",
            "stroke",
            "stroke-width",
            "fill-rule",
            "stroke-linecap",
            "stroke-linejoin",
            "fill-opacity",
            "stroke-opacity",
            "color",
            "version",
            "xmlns",
            "xmlns:xlink",
            "width",
            "height",
            "viewBox",
            "preserveAspectRatio",
        ];
        if !common.contains(&name) && !extra_allowed.contains(&name) {
            return err(format!("атрибут «{name}» не поддерживается"));
        }
    }
    Ok(())
}

pub fn import_svg(data: &[u8]) -> Result<Vec<Draft>> {
    if data.len() > MAX_FILE_BYTES {
        return Err(Error::Limit("размера входного файла (8 МиБ)"));
    }
    let text = std::str::from_utf8(data).map_err(|_| Error::Format("SVG: не UTF-8".into()))?;
    let xml = roxmltree::Document::parse(text).map_err(|e| Error::Format(format!("SVG: {e}")))?;
    let root = xml.root_element();
    if root.tag_name().name() != "svg" {
        return err("корневой элемент не svg");
    }
    let w_attr = root
        .attribute("width")
        .ok_or_else(|| Error::Format("SVG: нет width".into()))?;
    let h_attr = root
        .attribute("height")
        .ok_or_else(|| Error::Format("SVG: нет height".into()))?;
    let (w_mm, w_px) = parse_len(w_attr)?;
    let (h_mm, h_px) = parse_len(h_attr)?;
    // разумные границы до любых делений и полигонизации
    if w_mm > 64.0 * MAX_BED_MM || h_mm > 64.0 * MAX_BED_MM {
        return err("размеры SVG вне разумных границ");
    }

    if let Some(par) = root.attribute("preserveAspectRatio") {
        let v = par.trim();
        if v == "none" || v.contains("slice") {
            return err("preserveAspectRatio none/slice не поддерживается");
        }
    }

    // пользовательские единицы -> мм, единый масштаб
    let (uw, uh) = if let Some(vb) = root.attribute("viewBox") {
        let nums: Vec<f64> = vb
            .split([' ', ','])
            .filter(|s| !s.is_empty())
            .map(|s| s.parse::<f64>())
            .collect::<std::result::Result<_, _>>()
            .map_err(|_| Error::Format("SVG: нечисловой viewBox".into()))?;
        if nums.len() != 4 {
            return err("viewBox должен содержать 4 числа");
        }
        if nums[0].abs() > 1e-9 || nums[1].abs() > 1e-9 {
            return err("viewBox с ненулевым началом не поддерживается");
        }
        if nums.iter().any(|v| !v.is_finite()) {
            return err("viewBox содержит бесконечность");
        }
        if nums[2] <= 0.0 || nums[3] <= 0.0 {
            return err("viewBox нулевого размера");
        }
        let sx = w_mm / nums[2];
        let sy = h_mm / nums[3];
        if (sx - sy).abs() / sx.max(sy) > 1e-3 {
            return err("неоднородный масштаб viewBox не поддерживается");
        }
        (nums[2], nums[3])
    } else {
        (w_px, h_px)
    };
    check_attrs(
        &root,
        &["width", "height", "viewBox", "preserveAspectRatio"],
    )?;

    let scale = w_mm / uw;
    if !scale.is_finite() || scale <= 0.0 {
        return err("масштаб SVG не конечен");
    }
    let uh_mm = uh * scale;
    let mut drafts = Vec::new();
    let mut counter = 0usize;
    let mut remaining = MAX_DOC_POINTS;
    walk(
        &root,
        scale,
        uh_mm,
        &mut drafts,
        &mut counter,
        0,
        &mut remaining,
    )?;
    if drafts.is_empty() {
        return err("нет поддерживаемой геометрии");
    }
    Ok(drafts)
}

const MAX_GROUP_DEPTH: usize = 64;

fn walk(
    node: &roxmltree::Node,
    scale: f64,
    h_mm: f64,
    out: &mut Vec<Draft>,
    counter: &mut usize,
    depth: usize,
    remaining: &mut usize,
) -> Result<()> {
    if depth > MAX_GROUP_DEPTH {
        return err("вложенность групп глубже 64");
    }
    if out.len() >= MAX_OBJECTS {
        return Err(Error::Limit("объектов при импорте SVG"));
    }
    for child in node.children().filter(|n| n.is_element()) {
        let tag = child.tag_name().name();
        match tag {
            "g" => {
                check_attrs(&child, &[])?;
                walk(&child, scale, h_mm, out, counter, depth + 1, remaining)?;
            }
            "svg" => {
                return err(
                    "вложенный <svg> со своим viewport не поддерживается — разверните в группу",
                );
            }
            "title" | "desc" | "metadata" | "defs" => {
                if child
                    .children()
                    .any(|n| n.is_element() && !matches!(n.tag_name().name(), "title" | "desc"))
                {
                    return err(format!("элемент «{tag}» с содержимым не поддерживается"));
                }
            }
            "rect" | "line" | "circle" | "ellipse" | "polygon" | "polyline" | "path" => {
                if child.children().any(|n| n.is_element()) {
                    return err(format!(
                        "элемент «{tag}» с дочерними элементами не поддерживается"
                    ));
                }
                // пределы непосредственно перед конвертацией, а не только
                // при входе в обход: документ растёт по ходу разбора
                if out.len() >= MAX_OBJECTS {
                    return Err(Error::Limit("объектов при импорте SVG"));
                }
                if *remaining == 0 {
                    return Err(Error::Limit("точек документа при импорте SVG"));
                }
                *counter += 1;
                let name = child
                    .attribute("id")
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format!("svg-{tag}-{counter}"));
                let d = convert_shape(&child, tag, scale, h_mm, &name, remaining)?;
                out.push(d);
            }
            other => {
                return err(format!("элемент «{other}» не поддерживается"));
            }
        }
    }
    Ok(())
}

fn num_attr(node: &roxmltree::Node, name: &str, default: f64) -> Result<f64> {
    match node.attribute(name) {
        None => Ok(default),
        Some(v) => v
            .parse::<f64>()
            .map_err(|_| Error::Format(format!("SVG: «{name}» не число")))
            .and_then(|x| {
                if x.is_finite() {
                    Ok(x)
                } else {
                    Err(Error::Format(format!("SVG: «{name}» бесконечность")))
                }
            }),
    }
}

fn flip(y: f64, h_mm: f64) -> f64 {
    h_mm - y
}

fn draft_path(contours_mm: Vec<(Vec<[f64; 2]>, bool)>, name: &str) -> Result<Draft> {
    // объединяем кольца одного источника в один объект
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for (pts, _) in &contours_mm {
        for p in pts {
            min[0] = min[0].min(p[0]);
            min[1] = min[1].min(p[1]);
            max[0] = max[0].max(p[0]);
            max[1] = max[1].max(p[1]);
        }
    }
    let span = [max[0] - min[0], max[1] - min[1]];
    let mut contours = Vec::new();
    for (pts, closed) in &contours_mm {
        let norm: Vec<[f64; 2]> = pts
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
        contours.push(Contour {
            points: norm,
            closed: *closed,
        });
    }
    Ok(Draft {
        name: name.to_string(),
        origin: min,
        size: span,
        shape: Shape::Path { contours },
    })
}

fn convert_shape(
    node: &roxmltree::Node,
    tag: &str,
    scale: f64,
    h_mm: f64,
    name: &str,
    remaining: &mut usize,
) -> Result<Draft> {
    let mm = |v: f64| -> Result<f64> {
        let x = v * scale;
        if !x.is_finite() || x.abs() > 4.0 * MAX_BED_MM {
            return err("координата элемента вне диапазона");
        }
        Ok(x)
    };
    match tag {
        "rect" => {
            check_attrs(node, &["x", "y", "width", "height", "rx", "ry"])?;
            let rx = num_attr(node, "rx", 0.0)?;
            let ry = num_attr(node, "ry", 0.0)?;
            if rx.abs() > 1e-12 || ry.abs() > 1e-12 {
                return err("скруглённые rect (rx/ry) не поддерживаются");
            }
            let x = mm(num_attr(node, "x", 0.0)?)?;
            let y = mm(num_attr(node, "y", 0.0)?)?;
            let w = mm(num_attr(node, "width", 0.0)?)?;
            let h = mm(num_attr(node, "height", 0.0)?)?;
            if w <= 0.0 || h <= 0.0 {
                return err("rect нулевого размера");
            }
            Ok(Draft {
                name: name.to_string(),
                origin: [x, flip(y + h, h_mm)],
                size: [w, h],
                shape: Shape::Rect,
            })
        }
        "circle" | "ellipse" => {
            check_attrs(node, &["cx", "cy", "r", "rx", "ry"])?;
            let cx = mm(num_attr(node, "cx", 0.0)?)?;
            let cy = mm(num_attr(node, "cy", 0.0)?)?;
            let (rx, ry) = if tag == "circle" {
                let r = mm(num_attr(node, "r", 0.0)?)?;
                (r, r)
            } else {
                (
                    mm(num_attr(node, "rx", 0.0)?)?,
                    mm(num_attr(node, "ry", 0.0)?)?,
                )
            };
            if rx <= 0.0 || ry <= 0.0 {
                return err("ellipse/circle нулевого радиуса");
            }
            Ok(Draft {
                name: name.to_string(),
                origin: [cx - rx, flip(cy + ry, h_mm)],
                size: [rx * 2.0, ry * 2.0],
                shape: Shape::Ellipse,
            })
        }
        "line" => {
            check_attrs(node, &["x1", "y1", "x2", "y2"])?;
            let x1 = mm(num_attr(node, "x1", 0.0)?)?;
            let y1 = mm(num_attr(node, "y1", 0.0)?)?;
            let x2 = mm(num_attr(node, "x2", 0.0)?)?;
            let y2 = mm(num_attr(node, "y2", 0.0)?)?;
            draft_path(
                vec![(vec![[x1, flip(y1, h_mm)], [x2, flip(y2, h_mm)]], false)],
                name,
            )
        }
        "polygon" | "polyline" => {
            check_attrs(node, &["points"])?;
            let raw = node
                .attribute("points")
                .ok_or_else(|| Error::Format("SVG: нет points".into()))?;
            // ограниченный потоковый разбор: число чисел ограничено до
            // выделения точек, нечисла и бесконечности — отказ
            let parts: Vec<&str> = raw
                .split([' ', ',', '\n', '\t'])
                .filter(|s| !s.is_empty())
                .collect();
            if parts.len() > MAX_CONTOUR_POINTS * 2 {
                return Err(Error::Limit("точек polyline/polygon при импорте SVG"));
            }
            let mut nums: Vec<f64> = Vec::with_capacity(parts.len());
            for s in &parts {
                let v: f64 = s
                    .parse()
                    .map_err(|_| Error::Format("SVG: нечисловые points".into()))?;
                if !v.is_finite() {
                    return err("бесконечность в points");
                }
                nums.push(v);
            }
            if !nums.len().is_multiple_of(2) || nums.len() < 4 {
                return err("points должны быть парами координат");
            }
            let mut pts: Vec<[f64; 2]> = Vec::with_capacity(nums.len() / 2);
            for c in nums.chunks(2) {
                let (px, py) = (mm(c[0])?, mm(c[1])?);
                push_pt(&mut pts, [px, flip(py, h_mm)], remaining)?;
            }
            let closed = tag == "polygon";
            if closed && pts.len() < 3 {
                return err("polygon короче трёх точек");
            }
            draft_path(vec![(pts, closed)], name)
        }
        "path" => {
            check_attrs(node, &["d"])?;
            let d = node
                .attribute("d")
                .ok_or_else(|| Error::Format("SVG: path без d".into()))?;
            let contours = parse_path(d, scale, h_mm, remaining)?;
            draft_path(contours, name)
        }
        _ => unreachable!(),
    }
}

/// Добавление точки с учётом бюджетов: контура и всего документа.
fn push_pt(cur: &mut Vec<[f64; 2]>, p: [f64; 2], remaining: &mut usize) -> Result<()> {
    if cur.len() >= MAX_CONTOUR_POINTS {
        return Err(Error::Limit("точек контура при импорте SVG"));
    }
    if *remaining == 0 {
        return Err(Error::Limit("точек документа при импорте SVG"));
    }
    cur.push(p);
    *remaining -= 1;
    Ok(())
}

/// Полигонизация ОДНОГО сегмента кривой (от `from` до конца) через kurbo:
/// никогда не собирается гигантский BezPath — каждая кривая уплощается
/// по мере разбора, точки списываются из бюджета в момент генерации.
/// Первая точка (начало сегмента) не дублируется — она уже в контуре.
fn flatten_segment(
    bez: &BezPath,
    cur: &mut Vec<[f64; 2]>,
    remaining: &mut usize,
    h_mm: f64,
) -> Result<()> {
    let mut pts: Vec<kurbo::Point> = Vec::new();
    let mut overflow = false;
    kurbo::flatten(bez.clone(), FLATTEN_TOL_MM, |el| {
        // ограничение работает внутри обратного вызова kurbo: после
        // исчерпания бюджета точки не копятся, разбор остановится ошибкой
        if pts.len() >= MAX_CONTOUR_POINTS || pts.len() > *remaining {
            overflow = true;
            return;
        }
        match el {
            kurbo::PathEl::MoveTo(p) => pts.push(p),
            kurbo::PathEl::LineTo(p) => pts.push(p),
            _ => {}
        }
    });
    if overflow {
        return Err(Error::Limit("точек кривой при импорте SVG"));
    }
    for p in pts.into_iter().skip(1) {
        if !p.x.is_finite() || !p.y.is_finite() {
            return err("нечисловые координаты после полигонизации");
        }
        push_pt(cur, [p.x, flip(p.y, h_mm)], remaining)?;
    }
    Ok(())
}

/// Разбор `d`: каждый сегмент обрабатывается немедленно, координаты
/// проверяются до входа в kurbo, бюджет точек списывается по мере генерации.
fn parse_path(
    d: &str,
    scale: f64,
    h_mm: f64,
    remaining: &mut usize,
) -> Result<Vec<(Vec<[f64; 2]>, bool)>> {
    let mm = |v: f64| -> Result<f64> {
        let x = v * scale;
        if !x.is_finite() || x.abs() > 4.0 * MAX_BED_MM {
            return err("координата path вне диапазона");
        }
        Ok(x)
    };
    let mut contours: Vec<(Vec<[f64; 2]>, bool)> = Vec::new();
    let mut cur: Vec<[f64; 2]> = Vec::new();

    fn flush(cur: &mut Vec<[f64; 2]>, closed: bool, out: &mut Vec<(Vec<[f64; 2]>, bool)>) {
        let need = if closed { 3 } else { 2 };
        if cur.len() >= need {
            out.push((std::mem::take(cur), closed));
        } else {
            cur.clear();
        }
    }

    let mut pos = [0.0f64, 0.0]; // пользовательские единицы SVG
    let mut start = [0.0f64, 0.0];
    let mut have_pos = false;

    let parser = svgtypes::PathParser::from(d);
    let user_cap = 4.0 * MAX_BED_MM / scale.abs().max(1e-12);
    for seg in parser {
        let seg = seg.map_err(|e| Error::Format(format!("SVG path: {e}")))?;
        if !pos[0].is_finite()
            || !pos[1].is_finite()
            || pos[0].abs() > user_cap
            || pos[1].abs() > user_cap
        {
            return err("координаты path вне разумных границ");
        }
        use svgtypes::PathSegment as S;
        match seg {
            S::MoveTo { abs, x, y } => {
                flush(&mut cur, false, &mut contours);
                let p = if abs {
                    [x, y]
                } else {
                    [pos[0] + x, pos[1] + y]
                };
                pos = p;
                start = p;
                have_pos = true;
                push_pt(&mut cur, [mm(p[0])?, flip(mm(p[1])?, h_mm)], remaining)?;
            }
            S::LineTo { abs, x, y } => {
                if !have_pos {
                    return err("path начинается не с moveto");
                }
                let p = if abs {
                    [x, y]
                } else {
                    [pos[0] + x, pos[1] + y]
                };
                pos = p;
                push_pt(&mut cur, [mm(p[0])?, flip(mm(p[1])?, h_mm)], remaining)?;
            }
            S::HorizontalLineTo { abs, x } => {
                if !have_pos {
                    return err("path начинается не с moveto");
                }
                let px = if abs { x } else { pos[0] + x };
                pos = [px, pos[1]];
                push_pt(&mut cur, [mm(pos[0])?, flip(mm(pos[1])?, h_mm)], remaining)?;
            }
            S::VerticalLineTo { abs, y } => {
                if !have_pos {
                    return err("path начинается не с moveto");
                }
                let py = if abs { y } else { pos[1] + y };
                pos = [pos[0], py];
                push_pt(&mut cur, [mm(pos[0])?, flip(mm(pos[1])?, h_mm)], remaining)?;
            }
            S::CurveTo {
                abs,
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => {
                if !have_pos {
                    return err("path начинается не с moveto");
                }
                let rel = |vx: f64, vy: f64| {
                    if abs {
                        [vx, vy]
                    } else {
                        [pos[0] + vx, pos[1] + vy]
                    }
                };
                let c1 = rel(x1, y1);
                let c2 = rel(x2, y2);
                let p = rel(x, y);
                // все контрольные точки проверены до kurbo
                let mut bez = BezPath::new();
                bez.move_to((mm(pos[0])?, mm(pos[1])?));
                bez.curve_to(
                    (mm(c1[0])?, mm(c1[1])?),
                    (mm(c2[0])?, mm(c2[1])?),
                    (mm(p[0])?, mm(p[1])?),
                );
                flatten_segment(&bez, &mut cur, remaining, h_mm)?;
                pos = p;
            }
            S::SmoothCurveTo { .. } => {
                return err("команда S в path не поддерживается, разверните в C");
            }
            S::Quadratic { abs, x1, y1, x, y } => {
                if !have_pos {
                    return err("path начинается не с moveto");
                }
                let rel = |vx: f64, vy: f64| {
                    if abs {
                        [vx, vy]
                    } else {
                        [pos[0] + vx, pos[1] + vy]
                    }
                };
                let c = rel(x1, y1);
                let p = rel(x, y);
                let mut bez = BezPath::new();
                bez.move_to((mm(pos[0])?, mm(pos[1])?));
                bez.quad_to((mm(c[0])?, mm(c[1])?), (mm(p[0])?, mm(p[1])?));
                flatten_segment(&bez, &mut cur, remaining, h_mm)?;
                pos = p;
            }
            S::SmoothQuadratic { .. } => {
                return err("команда T в path не поддерживается, разверните в Q");
            }
            S::EllipticalArc { .. } => {
                return err("эллиптические дуги A в path не поддерживаются");
            }
            S::ClosePath { .. } => {
                if !have_pos {
                    return err("closepath без контура");
                }
                pos = start;
                flush(&mut cur, true, &mut contours);
                // продолжение после Z без moveto: новый подконтур начинается
                // в точке начала закрытого подконтура
                push_pt(&mut cur, [mm(pos[0])?, flip(mm(pos[1])?, h_mm)], remaining)?;
            }
        }
    }
    flush(&mut cur, false, &mut contours);
    if contours.is_empty() {
        return err("path не содержит геометрии");
    }
    Ok(contours)
}
