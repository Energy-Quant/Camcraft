//! GPUI vector plot of Photon plan strokes, with independent travel overlay.
use super::{bed::Frame, *};
use std::collections::{BTreeMap, HashMap, HashSet};

type Screen = Point<Pixels>;

pub(super) fn label(pos: Screen, text: String, ink: u32, window: &mut Window, cx: &mut App) {
    let run = TextRun {
        len: text.len(),
        font: window.text_style().font(),
        color: rgb(ink).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(text.into(), px(11.), &[run], None);
    if let Err(e) = line.paint(pos, px(15.), TextAlign::Left, None, window, cx) {
        eprintln!("Не удалось отрисовать подпись стола. {e}");
    }
}

pub(super) fn area(frame: Frame) -> Bounds<Pixels> {
    let b = frame.bounds;
    Bounds::new(
        b.origin + point(px(44.), px(10.)),
        size(b.size.width - px(55.), b.size.height - px(40.)),
    )
}

fn rect(window: &mut Window, a: Screen, w: Pixels, h: Pixels, ink: u32) {
    window.paint_quad(fill(Bounds::new(a, size(w, h)), rgb(ink)));
}

pub(super) fn grid(frame: Frame, window: &mut Window, cx: &mut App) {
    let [w, h] = frame.bed;
    let a = frame.screen([0., h]);
    let b = frame.screen([w, 0.]);
    let visible = area(frame);
    let step = 58. / frame.scale;
    let base = 10_f64.powf(step.log10().floor());
    let major = [1., 2., 5., 10.]
        .into_iter()
        .map(|n| n * base)
        .find(|n| *n >= step)
        .unwrap_or(step);
    let minor = major / 5.;
    if !minor.is_finite() || minor <= 0. {
        return;
    }
    let digits = (-major.log10().floor()).clamp(0., 8.) as usize;
    let mut labels = Vec::new();
    window.with_content_mask(Some(ContentMask { bounds: visible }), |window| {
        let bounds = Bounds::new(a, size(b.x - a.x, b.y - a.y));
        window.paint_quad(fill(bounds, rgb(0x343d49)));
        for axis in 0..2 {
            let count = (frame.bed[axis] / minor).floor().clamp(0., 100_000.) as usize;
            for i in 0..=count {
                let value = i as f64 * minor;
                let tick = i % 5 == 0;
                let ink = if tick { 0x505c6c } else { 0x3e4856 };
                let p = frame.screen([value, value]);
                let at = if axis == 0 {
                    if p.x < visible.left() || p.x > visible.right() {
                        continue;
                    }
                    rect(window, point(p.x, a.y), px(1.), b.y - a.y, ink);
                    if tick {
                        rect(
                            window,
                            point(p.x, b.y.min(visible.bottom())),
                            px(1.),
                            px(4.),
                            MUTED,
                        );
                    }
                    point(
                        (p.x - px(4.)).min(visible.right() - px(23.)),
                        b.y.min(visible.bottom()) + px(6.),
                    )
                } else {
                    if p.y < visible.top() || p.y > visible.bottom() {
                        continue;
                    }
                    rect(window, point(a.x, p.y), b.x - a.x, px(1.), ink);
                    if tick {
                        rect(
                            window,
                            point(a.x.max(visible.left()) - px(4.), p.y),
                            px(4.),
                            px(1.),
                            MUTED,
                        );
                    }
                    point(a.x.max(visible.left()) - px(36.), p.y - px(7.))
                };
                if tick {
                    labels.push((at, format!("{value:.digits$}")));
                }
            }
        }
        window.paint_quad(outline(bounds, rgb(0x8393a8), BorderStyle::Solid));
    });
    for (pos, text) in labels {
        label(pos, text, MUTED, window, cx);
    }
    let origin = frame.origin;
    if visible.contains(&origin) {
        rect(window, origin, px(22.), px(2.), BLUE);
        rect(
            window,
            origin - point(px(0.), px(20.)),
            px(2.),
            px(20.),
            SOFT,
        );
    }
}

// Bound the amount of geometry per GPUI primitive. A new subpath starts
// at each stroke, and at the shared vertex when splitting a long polyline.
struct Batch {
    path: PathBuilder,
    lines: usize,
    width: f32,
    ink: u32,
    dash: Option<f32>,
}

impl Batch {
    fn new(width: f32, ink: u32, dash: Option<f32>) -> Self {
        let mut path = PathBuilder::stroke(px(width));
        if let Some(d) = dash {
            path = path.dash_array(&[px(d), px(d)]);
        }
        Self {
            path,
            lines: 0,
            width,
            ink,
            dash,
        }
    }

    fn flush(&mut self, window: &mut Window) -> Result<(), String> {
        if self.lines == 0 {
            return Ok(());
        }
        let next = Self::new(self.width, self.ink, self.dash);
        let batch = std::mem::replace(self, next);
        let path = batch.path.build().map_err(|e| {
            eprintln!("Ошибка отрисовки плана. {e:?}");
            "Ошибка отображения · план показан не полностью".to_string()
        })?;
        window.paint_path(path, rgb(batch.ink));
        Ok(())
    }

    fn add(
        &mut self,
        points: &[[f64; 2]],
        frame: Frame,
        window: &mut Window,
    ) -> Result<(), String> {
        let Some((first, rest)) = points.split_first() else {
            return Ok(());
        };
        let mut prev = frame.screen(*first);
        let mut start = true;
        for &p in rest {
            let to = frame.screen(p);
            if prev == to {
                continue;
            }
            if self.lines >= 1024 {
                self.flush(window)?;
                start = true;
            }
            if start {
                self.path.move_to(prev);
                start = false;
            }
            self.path.line_to(to);
            self.lines += 1;
            prev = to;
        }
        Ok(())
    }
}

fn travels(frame: Frame, job: &Job, window: &mut Window) -> Result<(), String> {
    let moves = job.strokes.windows(2).filter_map(|pair| {
        let [a, b] = pair else { return None };
        Some([*a.points.last()?, *b.points.first()?])
    });
    // Scale dashes for large plans so tessellation remains bounded even offscreen.
    let length: f64 = moves
        .clone()
        .map(|[a, b]| (a[0] - b[0]).hypot(a[1] - b[1]) * frame.scale)
        .sum();
    let dash = (length / 500_000.).max(4.) as f32;
    let mut batch = Batch::new(1., 0x99a9c1, Some(dash));
    for pair in moves {
        batch.add(&pair, frame, window)?;
    }
    batch.flush(window)
}

// Keep the real endpoints of each raster run. Bucket only its screen colour
// by relative power, to avoid a separate GPUI primitive for each grey pixel.
fn raster(
    frame: Frame,
    job: &Job,
    ops: &HashMap<u64, &Operation>,
    selected: bool,
    window: &mut Window,
) -> Result<(), String> {
    let mut tones = BTreeMap::new();
    for stroke in &job.strokes {
        if (Some(stroke.operation_id) == job.selected) != selected {
            continue;
        }
        let op = ops
            .get(&stroke.operation_id)
            .ok_or("Неизвестная операция в плане")?;
        if op.mode != Mode::Raster {
            continue;
        }
        let level = (31. * stroke.power_pct / op.power_pct).clamp(0., 31.) as u32;
        let batch = tones.entry(level).or_insert_with(|| {
            let r = 69 + level * 6;
            let g = 51 + level * 5;
            let b = if selected {
                45 + level * 3
            } else {
                30 + level * 2
            };
            Batch::new(
                if selected { 1.8 } else { 1. },
                (r << 16) | (g << 8) | b,
                None,
            )
        });
        batch.add(&stroke.points, frame, window)?;
    }
    for (_, mut batch) in tones {
        batch.flush(window)?;
    }
    Ok(())
}

pub(super) fn paths(
    frame: Frame,
    job: &Job,
    show_travels: bool,
    window: &mut Window,
) -> Result<(), String> {
    let bounds = area(frame);
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        let ops: HashMap<_, _> = job.doc().operations.iter().map(|op| (op.id, op)).collect();
        let active: HashSet<_> = ops
            .values()
            .filter(|op| op.enabled)
            .map(|op| op.object_id)
            .collect();
        let selected = job
            .selected
            .and_then(|id| ops.get(&id))
            .map(|op| op.object_id);
        let mut guide = Batch::new(1.15, 0x94a2b3, None);
        let mut picked = Batch::new(1.9, 0xcbd6e6, None);
        for outline in &job.outlines {
            if active.contains(&outline.object_id) {
                continue;
            }
            let batch = if Some(outline.object_id) == selected {
                &mut picked
            } else {
                &mut guide
            };
            for line in &outline.lines {
                batch.add(line, frame, window)?;
            }
        }
        guide.flush(window)?;
        picked.flush(window)?;
        if show_travels {
            travels(frame, job, window)?;
        }
        if ops.values().any(|op| op.mode == Mode::Raster) {
            raster(frame, job, &ops, false, window)?;
        }
        let mut ordinary = None::<Batch>;
        for s in job
            .strokes
            .iter()
            .filter(|s| Some(s.operation_id) != job.selected)
        {
            let mode = ops
                .get(&s.operation_id)
                .ok_or("Неизвестная операция в плане")?
                .mode;
            if mode == Mode::Raster {
                continue;
            }
            let ink = color(mode);
            if ordinary.as_ref().is_some_and(|p| p.ink != ink)
                && let Some(mut old) = ordinary.take()
            {
                old.flush(window)?;
            }
            let width = if mode == Mode::Fill { 1. } else { 1.65 };
            ordinary
                .get_or_insert_with(|| Batch::new(width, ink, None))
                .add(&s.points, frame, window)?;
        }
        if let Some(mut batch) = ordinary {
            batch.flush(window)?;
        }
        if let Some(id) = job.selected
            && let Some(op) = ops.get(&id)
        {
            if op.mode == Mode::Raster {
                return raster(frame, job, &ops, true, window);
            }
            let dense = op.mode == Mode::Fill;
            for (width, ink) in [
                (if dense { 2.3 } else { 4.5 }, color(op.mode)),
                (1., if dense { 0xc7e4ff } else { 0xffffff }),
            ] {
                let mut selected = Batch::new(width, ink, None);
                for s in job.strokes.iter().filter(|s| s.operation_id == id) {
                    selected.add(&s.points, frame, window)?;
                }
                selected.flush(window)?;
            }
        }
        Ok(())
    })
}
