//! CamCraft planar stock brief: +Z height comparison using camcraft-sim's part_surface.
use crate::{mill::Blank, surfaces::Part};
use camcraft_geometry::geometry::{Point3, Triangle};
use camcraft_sim::stock_sim::{Dexel, cells_across, part_surface};

#[cfg(test)]
mod tests;

const MAX_RASTER_WORK: usize = 40_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Band {
    Near,
    Extra,
    Outside,
    Below,
    Unknown,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Deviation {
    pub extra_mm3: f64,
    pub outside_mm3: f64,
    pub below_mm3: f64,
    pub max_extra_mm: f64,
    pub max_below_mm: f64,
    pub unknown_mm2: f64,
}

pub(super) struct Map {
    pub bands: Vec<Band>,
    pub stats: Deviation,
    pub removed_mm3: f64,
}

fn height(z: f64, dz: f64) -> Result<f64, String> {
    if !z.is_finite() || z < -dz - super::Z_TOL_MM || z > super::Z_TOL_MM {
        return Err("Высота при сравнении с деталью вне заготовки или неконечна.".into());
    }
    Ok(z.clamp(-dz, 0.))
}

// Bound all per-body grid scans and triangle bounding boxes before rasterizing any body.
fn prepare(part: &Part, blank: Blank, dex: &Dexel) -> Result<Vec<Vec<Triangle>>, String> {
    let bodies = part.mesh_bodies()?;
    if bodies.is_empty() {
        return Err("В детали нет тел для сравнения высот.".into());
    }
    let mut work = dex.nx.saturating_mul(dex.ny).saturating_mul(bodies.len());
    let [dx, dy, dz] = blank.size();
    let point = |[x, y, z]: [f32; 3]| {
        super::block_point(blank, Point3::new(f64::from(x), f64::from(y), f64::from(z)))
    };
    let span = |a: f64, b: f64, c: f64, limit: usize| {
        let extent = a.max(b).max(c) - a.min(b).min(c);
        ((extent / dex.cell).ceil() + 3.).min(limit as f64) as usize
    };
    let mut prepared = Vec::with_capacity(bodies.len());
    for (i, body) in bodies.into_iter().enumerate() {
        if body.is_empty() {
            return Err(format!("В теле {} нет треугольников.", i + 1));
        }
        let mut facets = Vec::with_capacity(body.len());
        for vertices in body {
            let [a, b, c] = vertices.map(point);
            for p in [a, b, c] {
                if !p.is_finite()
                    || p.x < -super::Z_TOL_MM
                    || p.y < -super::Z_TOL_MM
                    || p.x > dx + super::Z_TOL_MM
                    || p.y > dy + super::Z_TOL_MM
                {
                    return Err(format!("Координаты тела {} вне заготовки.", i + 1));
                }
                height(p.z, dz)?;
            }
            let nx = span(a.x, b.x, c.x, dex.nx);
            let ny = span(a.y, b.y, c.y, dex.ny);
            work = work.saturating_add(nx.saturating_mul(ny));
            if work > MAX_RASTER_WORK {
                return Err(format!(
                    "Слишком сложная проекция детали: более {MAX_RASTER_WORK} проверок ячеек."
                ));
            }
            facets.push(Triangle::new(a, b, c));
        }
        prepared.push(facets);
    }
    Ok(prepared)
}

fn in_blank(dex: &Dexel, ix: usize, iy: usize, dx: f64, dy: f64) -> bool {
    let p = dex.center(ix, iy);
    // A shifted sample on the last edge can round a few ulps past the blank.
    let inside = |v: f64, extent: f64| v >= 0. && v <= extent + 8. * f64::EPSILON * extent;
    inside(p.x, dx) && inside(p.y, dy)
}

// A separate projection detects a missed body even if another body covers the same XY.
// The merged maximum cannot describe undercuts or cavities below the upper surface.
fn project(part: &Part, blank: Blank, dex: &Dexel) -> Result<Vec<f64>, String> {
    let bodies = prepare(part, blank, dex)?;
    let [dx, dy, dz] = blank.size();
    let mut nominal = vec![f64::NEG_INFINITY; dex.cells()];
    for (i, facets) in bodies.into_iter().enumerate() {
        let surface = part_surface(&facets, dex.x0, dex.y0, dex.cell, dex.nx, dex.ny);
        let mut hit = false;
        for (k, (top, z)) in nominal.iter_mut().zip(surface).enumerate() {
            if z == f64::NEG_INFINITY {
                continue;
            }
            let z = height(z, dz)?;
            if in_blank(dex, k % dex.nx, k / dex.nx, dx, dy) {
                hit = true;
                *top = (*top).max(z);
            }
        }
        if !hit {
            return Err(format!(
                "Проекция тела {} не покрывает ни одного центра ячейки внутри заготовки.",
                i + 1
            ));
        }
    }
    Ok(nominal)
}

pub(super) fn compare(part: &Part, blank: Blank, dex: &Dexel, tol: f64) -> Result<Map, String> {
    if !tol.is_finite() || tol <= 0. {
        return Err("Допуск сравнения высот должен быть конечным и положительным.".into());
    }
    if let Some(body) = part.open_body {
        return Err(format!(
            "Тело {}: оболочка открыта или имеет несогласованные швы.",
            body + 1
        ));
    }
    let [dx, dy, dz] = blank.size();
    if ![dx, dy, dz, dex.cell]
        .into_iter()
        .all(|v| v.is_finite() && v > 0.)
        || !(dx * dy * dz).is_finite()
        || !(dex.x0 == 0. || dex.x0 == -0.5 * dex.cell)
        || dex.y0 != dex.x0
        || dex.stock_z != 0.
        || dex.nx == 0
        || dex.ny == 0
        || dex.nx != cells_across(dx - dex.x0, dex.cell)
        || dex.ny != cells_across(dy - dex.y0, dex.cell)
    {
        return Err("Сетка сравнения высот не соответствует заготовке.".into());
    }
    let nominal = project(part, blank, dex)?;
    let mut stats = Deviation::default();
    let mut removed_mm3 = 0.;
    let mut bands = Vec::with_capacity(dex.cells());
    for (k, z) in nominal.into_iter().enumerate() {
        let (ix, iy) = (k % dex.nx, k / dex.nx);
        let area = super::mesh::area(dex, ix, iy, dx, dy);
        if !area.is_finite() || area <= 0. {
            return Err("Недопустимая площадь ячейки сравнения высот.".into());
        }
        let top = height(dex.top_at(k), dz)?;
        removed_mm3 -= top * area;
        if !in_blank(dex, ix, iy, dx, dy) {
            stats.unknown_mm2 += area;
            bands.push(Band::Unknown);
        } else if z == f64::NEG_INFINITY {
            stats.outside_mm3 += (top + dz) * area;
            bands.push(Band::Outside);
        } else {
            let delta = top - z;
            stats.extra_mm3 += delta.max(0.) * area;
            stats.below_mm3 += (-delta).max(0.) * area;
            stats.max_extra_mm = stats.max_extra_mm.max(delta);
            stats.max_below_mm = stats.max_below_mm.max(-delta);
            bands.push(if delta < -tol {
                Band::Below
            } else if delta > tol {
                Band::Extra
            } else {
                Band::Near
            });
        }
    }
    if !removed_mm3.is_finite() || removed_mm3 > dx * dy * dz + super::Z_TOL_MM {
        return Err("Недопустимый объём съёма на сетке сравнения.".into());
    }
    Ok(Map {
        bands,
        stats,
        removed_mm3,
    })
}
