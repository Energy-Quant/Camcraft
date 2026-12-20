//! Linked +Z inspection path over a planar cap, using CamCraft CL and fixture predicates.
use super::Setup;
use crate::{
    post::Axes,
    surfaces::Passes,
    tooling::{self, Rates},
    types::Overlay,
};
use camcraft_cl::cl::{Move, MoveKind, Toolpath};
use camcraft_geometry::geometry::{Aabb, Point3};
use camcraft_sim::fixture::{
    FIXTURE_HIT_TOL, FixtureBox, MAX_FIXTURE_DIM, band_hits_box, cylinder_hits_box,
};

const MAX_SEGMENTS: usize = 100_000;
const Z_ROUNDING_MM: f64 = 1e-6;
const CONTACT_MARGIN_MM: f64 = 0.001;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotionStats {
    pub safe_z: f64,
    pub link_mm: f64,
    pub plunge_mm: f64,
    pub plunge_s: f64,
    pub moves: usize,
    pub fixture_count: usize,
}

#[derive(Clone, Copy)]
struct Band {
    name: &'static str,
    lo: f64,
    hi: f64,
    radius: f64,
}

impl Band {
    fn new(name: &'static str, lo: f64, hi: f64, radius: f64) -> Result<Self, String> {
        if ![lo, hi, radius].into_iter().all(f64::is_finite) || lo < 0. || hi <= lo || radius <= 0.
        {
            return Err(format!("Некорректный габарит: {name}."));
        }
        Ok(Self {
            name,
            lo,
            hi,
            radius,
        })
    }

    fn hits(self, movement: &Move, fixture: &FixtureBox) -> bool {
        let (a, b) = (movement.from, movement.to);
        let margin = CONTACT_MARGIN_MM.max(2. * FIXTURE_HIT_TOL);
        let (lo, hi) = (
            a.z.min(b.z) + self.lo - margin,
            a.z.max(b.z) + self.hi + margin,
        );
        let radius = self.radius + margin;
        if a.x == b.x && a.y == b.y {
            cylinder_hits_box(a.x, a.y, lo, hi, radius, fixture)
        } else {
            band_hits_box(a.x, a.y, b.x, b.y, lo, hi, radius, fixture)
        }
    }
}

fn tool_bands(setup: Setup) -> Result<Vec<Band>, String> {
    let cut = setup.cut;
    let tool = tooling::tools()
        .get(cut.tool)
        .filter(|tool| tool.flat)
        .ok_or("Нужна плоская концевая фреза из каталога.")?;
    if !cut.stickout.is_finite()
        || cut.stickout < tool.flute
        || !tool.shank.is_finite()
        || tool.shank <= 0.
    {
        return Err("Некорректные размеры хвостовика или вылета.".into());
    }
    let mut bands = vec![Band::new("фреза", 0., tool.flute, tool.diameter / 2.)?];
    if cut.stickout > tool.flute {
        bands.push(Band::new(
            "хвостовик",
            tool.flute,
            cut.stickout,
            tool.shank.max(tool.diameter) / 2.,
        )?);
    }
    let (lo, hi, radius) = tooling::holder_envelope(cut)?;
    bands.push(Band::new("держатель", lo, hi, radius)?);
    Ok(bands)
}

fn box_valid(bounds: Aabb) -> bool {
    bounds.min.is_finite()
        && bounds.max.is_finite()
        && bounds.min.x < bounds.max.x
        && bounds.min.y < bounds.max.y
        && bounds.min.z <= bounds.max.z
        && [
            bounds.min.x,
            bounds.min.y,
            bounds.min.z,
            bounds.max.x,
            bounds.max.y,
            bounds.max.z,
        ]
        .into_iter()
        .all(|v| v.abs() <= MAX_FIXTURE_DIM)
}

fn point([x, y, z]: [f32; 3]) -> Point3 {
    Point3::new(x.into(), y.into(), z.into())
}

fn vertex(p: Point3) -> [f32; 3] {
    [p.x as f32, p.y as f32, p.z as f32]
}

fn planar_top(fill: &[[f32; 3]], top: f64) -> Result<f64, String> {
    let (triangles, rest) = fill.as_chunks::<3>();
    let z = f64::from(fill.first().ok_or("Нет выбранной верхней грани.")?[2]);
    if !z.is_finite()
        || (z - top).abs() > Z_ROUNDING_MM
        || !rest.is_empty()
        || triangles.iter().any(|triangle| {
            let [a, b, c] = triangle.map(point);
            let area = (b - a).cross(c - a).z;
            [a, b, c].iter().any(|p| !p.is_finite() || p.z != z) || !area.is_finite() || area <= 0.
        })
    {
        return Err("Нужна плоская грань +Z на общей верхней отметке.".into());
    }
    Ok(z)
}

fn path(passes: &Passes, z: f64, safe_z: f64, rates: &Rates) -> Result<Toolpath, String> {
    if !(1..=MAX_SEGMENTS).contains(&passes.segments.len())
        || !passes.length_mm.is_finite()
        || passes.length_mm <= 0.
        || ![rates.feed, rates.plunge]
            .into_iter()
            .all(|f| f.is_finite() && f > 0.)
    {
        return Err("Недопустимое число проходов, длина или подача.".into());
    }
    let mut moves = Vec::with_capacity(passes.segments.len() * 4);
    let mut previous = None;
    for (ix, segment) in passes.segments.iter().enumerate() {
        let [a, b] = segment.map(point);
        if !a.is_finite() || !b.is_finite() || a.z != z || b.z != z || a == b {
            return Err(format!(
                "Отрезок {}: нужен ненулевой проход в верхней плоскости.",
                ix + 1
            ));
        }
        let over_a = Point3::new(a.x, a.y, safe_z);
        let over_b = Point3::new(b.x, b.y, safe_z);
        if let Some(end) = previous.filter(|&end| end != over_a) {
            moves.push(Move::new(MoveKind::Rapid, end, over_a, None));
        }
        moves.extend([
            Move::new(MoveKind::Plunge, over_a, a, Some(rates.plunge)),
            Move::new(MoveKind::Feed, a, b, Some(rates.feed)),
            Move::new(MoveKind::Rapid, b, over_b, None),
        ]);
        previous = Some(over_b);
    }
    let path = Toolpath::new(moves);
    if !path.is_chained() || !path.all_finite() {
        return Err(
            "Последовательность движений разорвана или содержит недопустимые координаты.".into(),
        );
    }
    Ok(path)
}

fn check_move(
    segment: usize,
    movement: &Move,
    bands: &[Band],
    fixtures: &[(&str, FixtureBox)],
) -> Result<(), String> {
    for &(name, fixture) in fixtures {
        if let Some(band) = bands.iter().find(|band| band.hits(movement, &fixture)) {
            let kind = match movement.kind {
                MoveKind::Rapid if movement.from.z == movement.to.z => "переход",
                MoveKind::Rapid => "отвод",
                MoveKind::Plunge => "врезание",
                MoveKind::Feed => "рабочий ход",
            };
            return Err(format!(
                "Отрезок {segment}, {kind}: {} — {name}. Не исключено касание оснастки.",
                band.name
            ));
        }
    }
    Ok(())
}

pub(super) fn plan(
    passes: &Passes,
    setup: Setup,
    rates: &Rates,
    bounds: Aabb,
    overlay: &mut Overlay,
) -> Result<(MotionStats, Toolpath), String> {
    if setup.axes != Axes::Three
        || !box_valid(bounds)
        || !setup.cut.ap.is_finite()
        || setup.cut.ap <= 0.
        || !(1.0..=100.0).contains(&setup.clearance_mm)
    {
        return Err(
            "Нужны три оси, конечные габариты, положительный ap и зазор от 1 до 100 мм.".into(),
        );
    }
    let z = planar_top(&overlay.fill, bounds.max.z)?;
    let stock_top = setup.blank(bounds)?.bounds.max.z;
    let safe_z = stock_top + setup.clearance_mm;
    let rounded = safe_z as f32;
    let safe_z = f64::from(if f64::from(rounded) < safe_z {
        rounded.next_up()
    } else {
        rounded
    });
    if !safe_z.is_finite() || safe_z <= z || safe_z <= stock_top {
        return Err("Нельзя представить высоту перехода над заготовкой.".into());
    }
    if overlay.isolated.is_some() || !overlay.cuts.iter().eq(passes.segments.iter().flatten()) {
        return Err("Слой проходов не совпадает с расчётом.".into());
    }
    let boxes = setup.accessories.boxes(setup.fixture_bounds(bounds)?)?;
    if overlay.fixture.is_empty() != boxes.is_empty()
        || overlay.fixture.len() % 2 != 0
        || !overlay.fixture.iter().flatten().all(|v| v.is_finite())
    {
        return Err("Отсутствуют или повреждены линии оснастки.".into());
    }
    let fixtures = boxes
        .into_iter()
        .map(|(name, bounds)| {
            if !box_valid(bounds) || bounds.min.z >= bounds.max.z {
                return Err(format!("Некорректный габарит оснастки: {name}."));
            }
            Ok((
                name,
                FixtureBox {
                    min: bounds.min,
                    max: bounds.max,
                },
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let bands = tool_bands(setup)?;
    let path = path(passes, z, safe_z, rates)?;
    let mut stats = MotionStats {
        safe_z,
        moves: path.len(),
        fixture_count: fixtures.len(),
        ..MotionStats::default()
    };
    let mut links = Vec::new();
    let mut approaches = Vec::new();
    let mut segment = 1;
    for movement in &path.moves {
        check_move(segment, movement, &bands, &fixtures)?;
        let (a, b) = (movement.from, movement.to);
        let length = (b.x - a.x).hypot(b.y - a.y).hypot(b.z - a.z);
        let layer = match movement.kind {
            MoveKind::Rapid => {
                stats.link_mm += length;
                segment += usize::from(a.z != b.z);
                &mut links
            }
            MoveKind::Plunge => {
                stats.plunge_mm += length;
                stats.plunge_s += 60. * length / movement.feed.ok_or("Нет подачи врезания.")?;
                &mut approaches
            }
            MoveKind::Feed => continue,
        };
        layer.extend([vertex(a), vertex(b)]);
    }
    if ![stats.link_mm, stats.plunge_mm, stats.plunge_s]
        .into_iter()
        .all(|v| v.is_finite() && v > 0.)
    {
        return Err("Длина или время вспомогательных движений вне диапазона.".into());
    }
    overlay.links = links;
    overlay.approaches = approaches;
    overlay.checked_fixture = !fixtures.is_empty();
    Ok((stats, path))
}

#[cfg(test)]
mod tests;
