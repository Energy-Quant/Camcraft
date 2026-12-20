//! Classic RDC6442S (0x88), single-tube vector jobs. Offline writer and
//! codec only; this embedded build omits transport.
//! Wire references, scope and MIT notice: `docs/RUIDA.ru.md`.

mod codec;

use crate::model::{Document, Error, LocatedError, Mode, Operation, Result, Stroke};
use crate::plan;

type Point = [u32; 2]; // absolute micrometres from the top-left machine zero

#[derive(Clone, Copy)]
struct Bounds {
    min: Point,
    max: Point,
}

impl Bounds {
    fn at(point: Point) -> Self {
        Self {
            min: point,
            max: point,
        }
    }

    fn include(&mut self, point: Point) {
        for (i, value) in point.into_iter().enumerate() {
            self.min[i] = self.min[i].min(value);
            self.max[i] = self.max[i].max(value);
        }
    }
}

struct Layer {
    bounds: Bounds,
    speed_um_s: u32,
    power: u16,
    strokes: Vec<Vec<Point>>,
}

pub(crate) struct RdJob {
    work: Bounds,
    layers: Vec<Layer>,
}

fn machine_point([x, y]: [f64; 2], bed: [f64; 2]) -> Result<Point> {
    if !(0.0..=bed[0]).contains(&x) || !(0.0..=bed[1]).contains(&y) {
        return Err(Error::OutOfBed(format!("точка RD ({x}; {y})")));
    }
    let p = [x, bed[1] - y].map(|v| (v * 1000.0).round() as u32);
    if (0..2).any(|i| f64::from(p[i]) / 1000.0 > bed[i]) {
        return Err(Error::OutOfBed(
            "округление до микрометра вывело точку за границу стола".into(),
        ));
    }
    Ok(p)
}

/// Encode a file only. One contiguous RD layer per enabled Photon operation;
/// pass expansion, contour order and hatch travel come from the common planner.
pub fn export_rd(doc: &Document) -> Result<Vec<u8>> {
    // Preflight before even expanding a raster. plan() validates the complete
    // document before producing strokes; unsupported operations never vanish.
    let active = || doc.operations.iter().filter(|op| op.enabled);
    check_layer_count(active()).map_err(|err| err.error)?;
    for op in active() {
        check_operation(op)?;
    }
    let job = prepare_job(doc, plan::plan(doc)?).map_err(|err| err.error)?;
    Ok(codec::file(job.work, &job.layers))
}

pub(crate) fn check_layer_count<'a>(
    mut active: impl Iterator<Item = &'a Operation>,
) -> std::result::Result<(), LocatedError> {
    const MAX_PARTS: usize = 32; // policy of this profile, not a 7-bit wrap
    if let Some(op) = active.nth(MAX_PARTS) {
        return Err(LocatedError::at_operation(
            Error::Limit("не более 32 включённых операций в профиле RD"),
            op,
        ));
    }
    Ok(())
}

pub(crate) fn check_operation(op: &Operation) -> Result<()> {
    if op.mode == Mode::Raster {
        return Err(Error::Format(format!(
            "операция {}: растр не поддерживается профилем RD; отключите его явно",
            op.id
        )));
    }
    if op.power_pct == 0.0 {
        return Err(Error::Format(format!(
            "операция {}: нулевая мощность; отключите операцию явно",
            op.id
        )));
    }
    Ok(())
}

pub(crate) fn prepare_job(
    doc: &Document,
    strokes: Vec<Stroke>,
) -> std::result::Result<RdJob, LocatedError> {
    let mut plan = strokes.into_iter().peekable();
    let mut layers = Vec::new();
    for op in doc.operations.iter().filter(|op| op.enabled) {
        let locate = |error| LocatedError::at_operation(error, op);
        let speed_um_s = (op.speed_mm_s * 1000.0).round() as u32;
        // Match the reference's 14-bit DAC scale. Never increase requested power.
        let power = (op.power_pct * 16383.0 / 100.0).floor() as u16;
        if speed_um_s == 0 || power == 0 {
            return Err(locate(Error::OutOfRange(
                "скорость или мощность не представима ненулевым значением RD",
            )));
        }
        let mut strokes = Vec::new();
        let mut bounds: Option<Bounds> = None;
        while let Some(stroke) = plan.next_if(|s| s.operation_id == op.id) {
            if stroke.speed_mm_s != op.speed_mm_s || stroke.power_pct != op.power_pct {
                return Err(locate(Error::Format(
                    "переменные скорость или мощность внутри слоя RD не поддерживаются".into(),
                )));
            }
            let mut points = Vec::with_capacity(stroke.points.len());
            for xy in stroke.points {
                let point = machine_point(xy, doc.bed_mm).map_err(locate)?;
                if points.last() == Some(&point) {
                    return Err(locate(Error::Degenerate(format!(
                        "операция {}: сегмент нулевой длины на сетке RD (1 мкм)",
                        op.id
                    ))));
                }
                bounds
                    .get_or_insert_with(|| Bounds::at(point))
                    .include(point);
                points.push(point);
            }
            if points.len() < 2 {
                return Err(locate(Error::Degenerate(
                    "штрих RD короче двух точек".into(),
                )));
            }
            strokes.push(points);
        }
        layers.push(Layer {
            bounds: bounds.ok_or_else(|| {
                locate(Error::Format(format!(
                    "пустой слой или иной порядок операции {}",
                    op.id
                )))
            })?,
            speed_um_s,
            power,
            strokes,
        });
    }
    if plan.next().is_some() {
        return Err(Error::Format("чередование операций в плане RD".into()).into());
    }
    let Some(first) = layers.first() else {
        return Err(Error::Degenerate("нет включённых операций для RD".into()).into());
    };
    let mut work = first.bounds;
    for layer in &layers[1..] {
        work.include(layer.bounds.min);
        work.include(layer.bounds.max);
    }
    Ok(RdJob { work, layers })
}
