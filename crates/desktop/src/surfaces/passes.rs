//! CamCraft planar rows by rounded region erosion and half-open polygon scan conversion.

use super::{Part, Passes};
use crate::strategy::Strategy;
use camcraft_geometry::geo2d::{ARC_TOL, Loop, Point2, Region, SCALE, segment_gap};

const MAX_ROWS: usize = 20_000;
const MAX_CHECKS: usize = 8_000_000;
const MAX_SEGMENTS: usize = 100_000;
const MAX_OFFSET_VERTICES: usize = 16_384;
const MAX_OFFSET_ESTIMATE: usize = 128_000;
const SIZE_ERROR: &str =
    "Слишком много проходов или слишком сложный контур. Увеличьте шаг либо упростите модель.";
const CONTOUR_ERROR: &str =
    "Контуры площадки пересекаются, касаются или не согласуются с её площадью.";

type Edge = (Point2, Point2);

pub(super) struct Surface {
    region: Region,
    boundary: Vec<Edge>,
    origin: Point2,
    z: f32,
    rounding: f64,
}

impl Part {
    pub(crate) fn directed_passes(
        &self,
        index: usize,
        diameter: f64,
        ae: f64,
        strategy: Strategy,
    ) -> Result<Passes, String> {
        let face = self
            .faces
            .get(index)
            .ok_or("Выберите грань для построения проходов.")?;
        let surface = face.surface.as_ref().ok_or_else(|| face.reason.clone())?;
        surface.scan(diameter, ae, strategy)
    }
}

impl Surface {
    pub(super) fn new(contours: Vec<Vec<[f32; 3]>>, area: f64, z: f32) -> Result<Self, String> {
        let first = contours
            .first()
            .and_then(|ring| ring.first())
            .ok_or(CONTOUR_ERROR)?;
        let origin = Point2::new(f64::from(first[0]), f64::from(first[1]));
        let max_xy = contours.iter().flatten().fold(1.0_f64, |m, p| {
            m.max(f64::from(p[0]).abs()).max(f64::from(p[1]).abs())
        });
        let loops: Vec<_> = contours
            .into_iter()
            .map(|vertices| {
                Loop::new(
                    vertices
                        .into_iter()
                        .map(|[x, y, _]| {
                            Point2::new(f64::from(x) - origin.x, f64::from(y) - origin.y)
                        })
                        .collect(),
                )
            })
            .collect::<Result<_, _>>()
            .map_err(|_| CONTOUR_ERROR)?;
        let net_area =
            loops[0].area().abs() - loops[1..].iter().map(|ring| ring.area().abs()).sum::<f64>();
        if net_area <= 0.0 || (net_area - area).abs() > 1e-8 + 1e-9 * area {
            return Err(CONTOUR_ERROR.into());
        }
        let boundary = check_boundary(&loops)?;
        let holes = loops.len() - 1;
        let perimeter: f64 = boundary
            .iter()
            .map(|&(a, b)| (b.x - a.x).hypot(b.y - a.y))
            .sum();
        let region = Region::new(loops).map_err(|_| CONTOUR_ERROR)?;
        if region.loops().len() != holes + 1
            || region.loops().iter().filter(|l| l.is_ccw()).count() != 1
            || (region.area() - area).abs() > (2.0 / SCALE) * perimeter + 1e-8
        {
            return Err(CONTOUR_ERROR.into());
        }
        let rounding = f64::from(f32::EPSILON) * max_xy;
        Ok(Self {
            region,
            boundary,
            origin,
            z,
            rounding,
        })
    }

    pub(super) fn passes(&self, diameter: f64, ae: f64) -> Result<Passes, String> {
        self.scan(diameter, ae, Strategy::Parallel)
    }

    fn scan(&self, diameter: f64, ae: f64, strategy: Strategy) -> Result<Passes, String> {
        if !diameter.is_finite() || diameter <= 0.0 || !ae.is_finite() || ae <= 0.0 || ae > diameter
        {
            return Err(
                "Укажите положительный диаметр и поперечный шаг не больше диаметра.".into(),
            );
        }
        // Allow for arc chords, lattice rounding and conversion back to the overlay's f32.
        let radius = diameter * 0.5;
        let inset = radius + ARC_TOL + 2.0 / SCALE + 2.0 * self.rounding;
        let stride = ae - 2.0 * self.rounding;
        if stride <= 0.0 {
            return Err("Поперечный шаг меньше точности координат модели.".into());
        }
        let (low, high) = self.region.bounds().ok_or(CONTOUR_ERROR)?;
        let empty = "Инструмент с учётом зазора не помещается на площадке.";
        if 2.0 * inset >= (high.x - low.x).min(high.y - low.y) {
            return Err(empty.into());
        }
        let chords = std::f64::consts::PI / (1.0 - ARC_TOL / inset).acos();
        if (chords.ceil() + 2.0) * self.boundary.len() as f64 > MAX_OFFSET_ESTIMATE as f64 {
            return Err("Слишком сложный контур для смещения на радиус инструмента.".into());
        }
        let inset = self
            .region
            .offset(-inset)
            .map_err(|_| "Не удалось сместить контуры на радиус инструмента.".to_owned())?;
        if inset.is_empty() {
            return Err(empty.into());
        }

        let mut result = Passes {
            segments: Vec::new(),
            length_mm: 0.0,
        };
        let mut rows_used = 0usize;
        let mut checks = 0usize;
        let along_y = strategy == Strategy::Cross;
        for band in bands(&inset, along_y)? {
            let span = band.high - band.low;
            let rows = (span / stride).ceil();
            if !(1.0..=MAX_ROWS as f64).contains(&rows) || rows_used + rows as usize > MAX_ROWS {
                return Err(SIZE_ERROR.into());
            }
            let rows = rows as usize;
            rows_used += rows;
            charge(&mut checks, rows.saturating_mul(band.edges.len()))?;
            let mut crossings = Vec::new();
            for row in 0..rows {
                let y = band.low + span * ((row as f64 + 0.5) / rows as f64);
                crossings.clear();
                // A vertex touch can yield a zero-length pair.
                crossings.extend(band.edges.iter().filter_map(|&edge| crossing_at(edge, y)));
                crossings.sort_unstable_by(f64::total_cmp);
                let before = result.segments.len();
                let (pairs, remainder) = crossings.as_chunks::<2>();
                if !remainder.is_empty() {
                    return Err("Не удалось однозначно пересечь контуры строкой прохода.".into());
                }
                for &[x1, x2] in pairs {
                    if x1 == x2 {
                        continue;
                    }
                    if result.segments.len() == MAX_SEGMENTS {
                        return Err(SIZE_ERROR.into());
                    }
                    charge(&mut checks, self.boundary.len())?;
                    let (segment, length) = self.segment(x1, x2, y, radius, along_y)?;
                    result.segments.push(segment);
                    result.length_mm += length;
                }
                if result.segments.len() == before {
                    return Err("На одной из строк не удалось построить полный проход.".into());
                }
                if strategy == Strategy::Alternate && row % 2 == 1 {
                    // A hole can split a row. Reverse the spans as well as their
                    // endpoints, never adding a connecting move across the gap.
                    let spans = &mut result.segments[before..];
                    spans.reverse();
                    for segment in spans {
                        segment.reverse();
                    }
                }
            }
        }
        if result.segments.is_empty() || !result.length_mm.is_finite() {
            return Err("Не удалось построить проходы по площадке.".into());
        }
        Ok(result)
    }

    fn segment(
        &self,
        x1: f64,
        x2: f64,
        y: f64,
        radius: f64,
        along_y: bool,
    ) -> Result<([[f32; 3]; 2], f64), String> {
        // Undo the scan transform before rounding and checking the original boundary.
        let segment = [x1, x2].map(|x| {
            let (x, y) = if along_y { (y, x) } else { (x, y) };
            [
                (x + self.origin.x) as f32,
                (y + self.origin.y) as f32,
                self.z,
            ]
        });
        let [a, b] = segment.map(|[x, y, _]| {
            Point2::new(f64::from(x) - self.origin.x, f64::from(y) - self.origin.y)
        });
        let length = if along_y { b.y - a.y } else { b.x - a.x };
        if !segment.iter().flatten().all(|v| v.is_finite())
            || length <= 0.0
            || !self.region.contains(a)
            || self
                .boundary
                .iter()
                .any(|&(p, q)| segment_gap(a, b, p, q) <= radius)
        {
            return Err("После округления координат зазор инструмента не подтверждён.".into());
        }
        Ok((segment, length))
    }
}

fn edges(ring: &Loop) -> impl Iterator<Item = Edge> + '_ {
    let points = ring.points();
    points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
}

fn crossing_at((a, b): Edge, y: f64) -> Option<f64> {
    // Half-open intervals count only the lower endpoint; horizontal edges
    // do not toggle parity.
    let (low, high) = if a.y <= b.y { (a, b) } else { (b, a) };
    (low.y <= y && y < high.y).then(|| low.x + (y - low.y) / (high.y - low.y) * (high.x - low.x))
}

fn check_boundary(loops: &[Loop]) -> Result<Vec<Edge>, String> {
    let mut boundary = Vec::new();
    for ring in loops {
        let start = boundary.len();
        let count = ring.points().len();
        for (i, (a, b)) in edges(ring).enumerate() {
            for (j, &(p, q)) in boundary.iter().enumerate() {
                let adjacent = j >= start && (j + 1 == start + i || (j == start && i + 1 == count));
                if !adjacent && segment_gap(a, b, p, q) <= 4.0 / SCALE {
                    return Err(CONTOUR_ERROR.into());
                }
            }
            if (a.x - b.x).hypot(a.y - b.y) <= 4.0 / SCALE {
                return Err(CONTOUR_ERROR.into());
            }
            boundary.push((a, b));
        }
    }
    Ok(boundary)
}

struct Band {
    low: f64,
    high: f64,
    edges: Vec<Edge>,
}

fn bands(region: &Region, along_y: bool) -> Result<Vec<Band>, String> {
    let loops = region.loops();
    if loops.len() > MAX_OFFSET_VERTICES
        || loops.iter().map(|ring| ring.points().len()).sum::<usize>() > MAX_OFFSET_VERTICES
    {
        return Err(SIZE_ERROR.into());
    }
    // Transpose only the scan edges. Winding and hole ownership must stay
    // in the original region, since transposition reverses orientation.
    let to_scan = |(a, b): Edge| {
        if along_y {
            (Point2::new(a.y, a.x), Point2::new(b.y, b.x))
        } else {
            (a, b)
        }
    };
    let mut outers: Vec<_> = loops
        .iter()
        .filter(|ring| ring.is_ccw())
        .map(|ring| {
            let edges: Vec<_> = edges(ring).map(to_scan).collect();
            let (low, high) = edges
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), (p, _)| {
                    (low.min(p.y), high.max(p.y))
                });
            (ring, ring.area(), Band { low, high, edges })
        })
        .collect();
    outers.sort_by(|a, b| a.1.total_cmp(&b.1));

    let mut checks = 0usize;
    for hole in loops.iter().filter(|ring| !ring.is_ccw()) {
        let hole_area = hole.area().abs();
        let probe = hole.points()[0];
        charge(&mut checks, outers.len())?;
        let mut owner = None;
        for (outer, area, band) in &mut outers {
            if *area > hole_area {
                charge(&mut checks, outer.points().len())?;
                let crossings = edges(outer)
                    .filter_map(|edge| crossing_at(edge, probe.y))
                    .filter(|&x| x > probe.x)
                    .count();
                if crossings % 2 == 1 {
                    owner = Some(band);
                    break;
                }
            }
        }
        let band = owner.ok_or("Внутренний контур после смещения остался без внешней границы.")?;
        band.edges.extend(edges(hole).map(to_scan));
    }
    Ok(outers.into_iter().map(|(_, _, band)| band).collect())
}

fn charge(checks: &mut usize, amount: usize) -> Result<(), String> {
    *checks = checks.saturating_add(amount);
    if *checks > MAX_CHECKS {
        return Err(SIZE_ERROR.into());
    }
    Ok(())
}
