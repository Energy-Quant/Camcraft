//! Center-sampled dexel height-field mesh for the CamCraft planar stock inspection.
use super::nominal::Band;
use crate::mill::Blank;
use crate::types::{Document, Mesh, Node, Overlay};
use camcraft_sim::stock_sim::Dexel;
use glam::Vec3;
use std::sync::Arc;

const MAX_VERTICES: usize = 2_000_000;
const LOWERED: usize = 0;
const UNTOUCHED: usize = 1;
const SIDE: usize = 2;
const RISER: usize = 3;
const BOTTOM: usize = 4;
const NEAR: usize = 5;
const EXTRA: usize = 6;
const OUTSIDE: usize = 7;
const BELOW: usize = 8;
const UNKNOWN: usize = 9;
const NEUTRAL: [f32; 3] = [0.36, 0.37, 0.39];
const COLORS: [[f32; 3]; 10] = [
    [0.14, 0.68, 0.68],
    [0.95, 0.62, 0.23],
    [0.50, 0.32, 0.20],
    [0.06, 0.38, 0.40],
    [0.23, 0.15, 0.10],
    [0.54, 0.68, 0.78],
    [1., 0.57, 0.11],
    [0.60, 0.38, 0.94],
    [1., 0.08, 0.08],
    [0.26, 0.27, 0.3],
];

struct Builder {
    ox: f64,
    oy: f64,
    oz: f64,
    vertices: usize,
    meshes: [Vec<[f32; 3]>; COLORS.len()],
}

impl Builder {
    fn new(blank: crate::mill::Blank) -> Self {
        Self {
            ox: blank.bounds.min.x - blank.origin.x,
            oy: blank.bounds.min.y - blank.origin.y,
            oz: blank.bounds.max.z - blank.origin.z,
            vertices: 0,
            meshes: std::array::from_fn(|_| Vec::new()),
        }
    }

    fn vertex(&self, x: f64, y: f64, z: f64) -> Result<[f32; 3], String> {
        let p = [x + self.ox, y + self.oy, z + self.oz];
        if !p.iter().all(|v| v.is_finite()) || p.iter().any(|v| !(*v as f32).is_finite()) {
            return Err("Координаты сетки остатка выходят за пределы сцены.".into());
        }
        Ok([p[0] as f32, p[1] as f32, p[2] as f32])
    }

    fn quad(
        &mut self,
        color: usize,
        a: [f64; 3],
        b: [f64; 3],
        c: [f64; 3],
        d: [f64; 3],
    ) -> Result<(), String> {
        if self.vertices.saturating_add(6) > MAX_VERTICES {
            return Err("Слишком много треугольников остатка для отображения.".into());
        }
        for p in [a, b, c, a, c, d] {
            let vertex = self.vertex(p[0], p[1], p[2])?;
            self.meshes[color].push(vertex);
        }
        self.vertices += 6;
        Ok(())
    }
}

fn edge(index: usize, pitch: f64, extent: f64) -> f64 {
    (index as f64 * pitch).min(extent)
}

pub(super) fn area(dex: &Dexel, ix: usize, iy: usize, dx: f64, dy: f64) -> f64 {
    let span = |start: f64, index: usize, count: usize, extent: f64| {
        let left = (start + index as f64 * dex.cell).max(0.);
        let next = index.saturating_add(1);
        let right = if next == count {
            extent
        } else {
            (start + next as f64 * dex.cell).min(extent)
        };
        right - left
    };
    span(dex.x0, ix, dex.nx, dx) * span(dex.y0, iy, dex.ny, dy)
}

fn spans(dex: &Dexel, dx: f64, dy: f64) -> Result<(), String> {
    if dex.x0 != 0. || dex.y0 != 0. || dex.stock_z != 0. || dex.nx == 0 || dex.ny == 0 {
        return Err("Несогласованная решётка заготовки.".into());
    }
    for ix in 0..dex.nx {
        if edge(ix + 1, dex.cell, dx) <= edge(ix, dex.cell, dx) {
            return Err("Вырожденная ячейка сетки по X.".into());
        }
    }
    for iy in 0..dex.ny {
        if edge(iy + 1, dex.cell, dy) <= edge(iy, dex.cell, dy) {
            return Err("Вырожденная ячейка сетки по Y.".into());
        }
    }
    Ok(())
}

fn quad_x(
    out: &mut Builder,
    x: f64,
    y0: f64,
    y1: f64,
    z0: f64,
    z1: f64,
    positive: bool,
    color: usize,
) -> Result<(), String> {
    if z1 <= z0 {
        return Ok(());
    }
    let a = [x, y0, z0];
    let b = [x, y1, z0];
    let c = [x, y1, z1];
    let d = [x, y0, z1];
    if positive {
        out.quad(color, a, b, c, d)
    } else {
        out.quad(color, a, d, c, b)
    }
}

fn quad_y(
    out: &mut Builder,
    y: f64,
    x0: f64,
    x1: f64,
    z0: f64,
    z1: f64,
    positive: bool,
    color: usize,
) -> Result<(), String> {
    if z1 <= z0 {
        return Ok(());
    }
    let a = [x0, y, z0];
    let b = [x1, y, z0];
    let c = [x1, y, z1];
    let d = [x0, y, z1];
    if positive {
        out.quad(color, a, d, c, b)
    } else {
        out.quad(color, a, b, c, d)
    }
}

pub(super) fn removed(blank: Blank, dex: &Dexel) -> Result<f64, String> {
    let [dx, dy, dz] = blank.size();
    if ![dx, dy, dz].into_iter().all(|v| v.is_finite() && v > 0.) {
        return Err("Некорректные размеры заготовки для отображения.".into());
    }
    if dex.nx.checked_mul(dex.ny).is_none() || !dex.cell.is_finite() {
        return Err("Некорректный размер или шаг сетки остатка.".into());
    }
    spans(dex, dx, dy)?;
    let ox = blank.bounds.min.x - blank.origin.x;
    let oy = blank.bounds.min.y - blank.origin.y;
    for ix in 0..dex.nx {
        let a = (edge(ix, dex.cell, dx) + ox) as f32;
        let b = (edge(ix + 1, dex.cell, dx) + ox) as f32;
        if !a.is_finite() || !b.is_finite() || b <= a {
            return Err("Шаг сетки по X не представим в координатах сцены.".into());
        }
    }
    for iy in 0..dex.ny {
        let a = (edge(iy, dex.cell, dy) + oy) as f32;
        let b = (edge(iy + 1, dex.cell, dy) + oy) as f32;
        if !a.is_finite() || !b.is_finite() || b <= a {
            return Err("Шаг сетки по Y не представим в координатах сцены.".into());
        }
    }
    let floor = -dz;
    let mut removed = 0.;
    for iy in 0..dex.ny {
        for ix in 0..dex.nx {
            let z = dex.top_at(ix + iy * dex.nx);
            if !z.is_finite() || z > 0. || z < floor {
                return Err("Некорректная высота ячейки остатка.".into());
            }
            if z < 0. {
                removed += -z * area(dex, ix, iy, dx, dy);
            }
        }
    }
    if !removed.is_finite() || removed < 0. {
        return Err("Не удалось получить конечный объём съёма.".into());
    }
    Ok(removed)
}

pub(super) fn build(
    blank: Blank,
    dex: &Dexel,
    bands: Option<&[Band]>,
) -> Result<(Arc<Overlay>, f64), String> {
    if bands.is_some_and(|map| dex.nx.checked_mul(dex.ny) != Some(map.len())) {
        return Err("Размер карты отклонений не совпадает с сеткой остатка.".into());
    }
    let removed = removed(blank, dex)?;
    let [dx, dy, dz] = blank.size();
    let floor = -dz;
    let pitch = dex.cell;
    let mut out = Builder::new(blank);
    for iy in 0..dex.ny {
        let y0 = edge(iy, pitch, dy);
        let y1 = edge(iy + 1, pitch, dy);
        let row = iy * dex.nx;
        let mut ix = 0;
        while ix < dex.nx {
            let z = dex.top_at(row + ix);
            let band = bands.map(|map| map[row + ix]);
            let start = ix;
            ix += 1;
            while ix < dex.nx && dex.top_at(row + ix) == z && bands.map(|map| map[row + ix]) == band
            {
                ix += 1;
            }
            let x0 = edge(start, pitch, dx);
            let x1 = edge(ix, pitch, dx);
            let color = match band {
                Some(Band::Near) => NEAR,
                Some(Band::Extra) => EXTRA,
                Some(Band::Outside) => OUTSIDE,
                Some(Band::Below) => BELOW,
                Some(Band::Unknown) => UNKNOWN,
                None if z == 0. => UNTOUCHED,
                None => LOWERED,
            };
            out.quad(color, [x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z])?;
        }
    }

    for iy in 0..dex.ny {
        let y0 = edge(iy, pitch, dy);
        let y1 = edge(iy + 1, pitch, dy);
        for ix in 1..dex.nx {
            let left = dex.top_at(ix - 1 + iy * dex.nx);
            let right = dex.top_at(ix + iy * dex.nx);
            if left != right {
                let x = edge(ix, pitch, dx);
                let (low, high, positive) = if left > right {
                    (right, left, true)
                } else {
                    (left, right, false)
                };
                quad_x(&mut out, x, y0, y1, low, high, positive, RISER)?;
            }
        }
    }
    for ix in 0..dex.nx {
        let x0 = edge(ix, pitch, dx);
        let x1 = edge(ix + 1, pitch, dx);
        for iy in 1..dex.ny {
            let near = dex.top_at(ix + (iy - 1) * dex.nx);
            let far = dex.top_at(ix + iy * dex.nx);
            if near != far {
                let y = edge(iy, pitch, dy);
                let (low, high, positive) = if near > far {
                    (far, near, true)
                } else {
                    (near, far, false)
                };
                quad_y(&mut out, y, x0, x1, low, high, positive, RISER)?;
            }
        }
    }

    for iy in 0..dex.ny {
        let y0 = edge(iy, pitch, dy);
        let y1 = edge(iy + 1, pitch, dy);
        let west = dex.top_at(iy * dex.nx);
        let east = dex.top_at(dex.nx - 1 + iy * dex.nx);
        quad_x(&mut out, 0., y0, y1, floor, west, false, SIDE)?;
        quad_x(&mut out, dx, y0, y1, floor, east, true, SIDE)?;
    }
    for ix in 0..dex.nx {
        let x0 = edge(ix, pitch, dx);
        let x1 = edge(ix + 1, pitch, dx);
        let south = dex.top_at(ix);
        let north = dex.top_at(ix + (dex.ny - 1) * dex.nx);
        quad_y(&mut out, 0., x0, x1, floor, south, false, SIDE)?;
        quad_y(&mut out, dy, x0, x1, floor, north, true, SIDE)?;
    }
    out.quad(
        BOTTOM,
        [0., 0., floor],
        [0., dy, floor],
        [dx, dy, floor],
        [dx, 0., floor],
    )?;

    let center = Vec3::new(
        (out.ox + dx / 2.) as f32,
        (out.oy + dy / 2.) as f32,
        (out.oz - dz / 2.) as f32,
    );
    let radius = (dx.hypot(dy).hypot(dz) / 2.) as f32;
    if !center.is_finite() || !radius.is_finite() || radius <= 0. {
        return Err("Не удалось ограничить отображение заготовки.".into());
    }
    let meshes = out
        .meshes
        .into_iter()
        .enumerate()
        .filter(|(_, vertices)| !vertices.is_empty())
        .map(|(color, vertices)| Mesh {
            node: Node::Model,
            vertices,
            color: if bands.is_some() && matches!(color, SIDE | RISER | BOTTOM) {
                NEUTRAL
            } else {
                COLORS[color]
            },
        })
        .collect::<Vec<_>>();
    if meshes.is_empty() {
        return Err("Остаток не содержит отображаемой геометрии.".into());
    }
    Ok((
        Arc::new(Overlay {
            isolated: Some(Document {
                name: "Заготовка · съём материала".into(),
                history: None,
                meshes,
                center,
                radius,
                has_machine: false,
                notes: vec![
                    "Центрально-выборочная сетка остатка. Не проверка УП, станка или столкновений."
                        .into(),
                ],
            }),
            ..Overlay::default()
        }),
        removed,
    ))
}

#[cfg(test)]
mod tests;
