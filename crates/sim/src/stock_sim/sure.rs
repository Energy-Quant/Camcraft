//! Issues #6224 and #6260: the "sure" cut of a program - a column is lowered only when the whole cell lies under one move's flat disc, to the highest height that disc leaves at the cell's four corners; our own derivation (convexity of the swept disc and of its height over the cell), no vendor material consulted.
//!
//! The column grid keeps one height per cell, read at the cell centre:
//! a cutter lowers the whole column when its footprint covers the
//! centre. A ridge narrower than one cell can then stand between two
//! lowered centres, and a 90-degree corner turned to the grid can stand
//! inside a lowered cell. Such a grid is no proof of air (#5873, #6224).
//!
//! The sure cut fixes the direction of the error, and keeps a cut that
//! ends flush with a cell edge (#6260):
//!
//! - A tool whose profile rises by `f(d)` at distance `d` from its axis
//!   leaves no stock above `z(t) + f(rho)` within `rho` of its axis, for
//!   each `rho` up to its radius, since `f` never falls outward. So a
//!   flat disc of radius `rho` riding `f(rho)` over the tip is a sure
//!   cut. Each tool gets one or two such discs ([`discs`]).
//! - The plan footprint of a disc on a straight move is a capsule, and
//!   a capsule is convex: when the four corners of a cell are inside
//!   it, so is the whole cell.
//! - Over that cell, the lowest height that the disc reaches at a point
//!   `p` is a convex function of `p` (the entry or exit parameter of the
//!   disc at `p` is a convex or concave function of `p`, and Z is linear
//!   in the parameter). A convex function takes its maximum over a
//!   square at a corner. The highest corner height thus bounds the cut
//!   at each point of the cell from above.
//! - An XY arc is cut as chords that stay within `cell / 8` of the arc at
//!   the same swept angle (and the same Z, which is linear in the angle);
//!   each chord's disc shrinks by that deviation, so it stays inside the
//!   arc's disc.
//!
//! A cell that no single move covers whole keeps its stock. The sure grid
//! can only keep more stock than the cut grid: it is for a law that
//! acquits on the grid's word, never for a rest pass.

use super::cut::{check_ops, first_posed, SimOp, POSED_REFUSAL};
use super::dexel::{reach, Dexel};
use super::dexel_arc::ArcSweep;
use super::kernel::StockError;
use crate::cl::{Move, MoveKind};
use crate::geometry::Point3;

/// The slack on the disc radius at a corner test, so that a cut flush
/// with a cell edge (a corner at exactly the radius) is not lost to the
/// last bit of a float. It lets a disc reach 1e-9 mm further than the
/// steel, far under every tolerance of Verify; such a corner reads the
/// height of the disc's touch point, and every other corner the height
/// of the steel's own reach.
const EDGE_SLACK: f64 = 1e-9;

/// The most chords one XY arc is cut into; a coarser split only shrinks
/// each chord's disc more, which keeps more stock.
const MAX_ARC_CHORDS: f64 = 4096.0;

/// The flat discs `(rho, rise)` that bound `op`'s tool from above: a
/// disc of radius `rho` lifted `rise = f(rho)` over the tip the moves
/// carry. A flat end is its own disc. A bull nose adds its flat bottom
/// at the tip, a ball a disc at 0.6 of its radius (its profile rises
/// 0.2 of the radius there), a cone (read from its virtual sharp) a disc
/// at half its radius. A disc with a number that is not finite, or not
/// positive, is left out: it cuts nothing.
fn discs(op: &SimOp<'_>) -> Vec<(f64, f64)> {
    let r = op.radius;
    let all = match (op.cone, op.corner) {
        (Some(cot), _) => vec![(0.5 * r, 0.5 * r * cot), (r, r * cot)],
        (None, Some(c)) => vec![(r - c, 0.0), (r, c)],
        (None, None) if op.ball => vec![(0.6 * r, 0.2 * r), (r, r)],
        (None, None) => vec![(r, 0.0)],
    };
    all.into_iter().filter(|(rho, rise)| rho.is_finite() && *rho > 0.0 && rise.is_finite() && *rise >= 0.0).collect()
}

/// Run the program's sure cut through `dex`: each column ends at or over
/// the stock at every point of its cell. Refused, before any column is
/// lowered, on the inputs that [`super::simulate`] refuses (a bad
/// number, a posed move). A move in a vertical-plane arc cuts nothing
/// here: a cut left out only keeps stock.
pub fn simulate_sure(dex: &mut Dexel, ops: &[SimOp]) -> Result<(), StockError> {
    check_ops(ops)?;
    for (i, op) in ops.iter().enumerate() {
        if let Some(k) = first_posed(op.moves) {
            return Err(StockError::Invalid(format!("op {i} move {k}: {POSED_REFUSAL}")));
        }
    }
    if !(dex.cell.is_finite() && dex.cell > 0.0) {
        return Err(StockError::Invalid(format!("the sure grid's cell {} is not finite-positive", dex.cell)));
    }
    for op in ops {
        for (rho, rise) in discs(op) {
            for m in op.moves {
                cut_move(dex, m, rho, rise);
            }
        }
    }
    Ok(())
}

/// One move's sure cut by a disc of radius `rho` lifted by `rise`.
fn cut_move(dex: &mut Dexel, m: &Move, rho: f64, rise: f64) {
    if m.kind == MoveKind::Rapid || !m.is_finite() {
        return;
    }
    let lift = |p: Point3| Point3::new(p.x, p.y, p.z + rise);
    let Some(arc) = m.arc else {
        corner_cut(dex, lift(m.from), lift(m.to), rho);
        return;
    };
    if !arc.plane.is_xy() {
        return;
    }
    // A degenerate arc is the straight chord the column engine cuts.
    let Some(sw) = ArcSweep::of(m, arc) else {
        corner_cut(dex, lift(m.from), lift(m.to), rho);
        return;
    };
    // Chords of `h` radians deviate at most `rad * h^2 / 8` from the arc
    // at the same angle: the second derivative of the arc in the chord
    // parameter is `rad * h^2`.
    let tol = dex.cell / 8.0;
    let n = (sw.span * (sw.rad / (8.0 * tol)).sqrt()).ceil().clamp(1.0, MAX_ARC_CHORDS);
    let h = sw.span / n;
    let r = rho - sw.rad * h * h / 8.0;
    if !r.is_finite() || r <= 0.0 {
        return;
    }
    let at = |tau: f64| {
        let a = sw.a0 + sw.dir * tau;
        let z = sw.from.z + (sw.to.z - sw.from.z) * (tau / sw.span) + rise;
        Point3::new(sw.ox + sw.rad * a.cos(), sw.oy + sw.rad * a.sin(), z)
    };
    // `n` is at most MAX_ARC_CHORDS, a whole number.
    for k in 0..n as usize {
        let (t0, t1) = (k as f64 * h, ((k + 1) as f64 * h).min(sw.span));
        corner_cut(dex, at(t0), at(t1), r);
    }
}

/// Lower each cell whose four corners the disc of radius `r` reaches on
/// the straight, Z-linear chord `a -> b`, to the highest of the lowest
/// heights the disc reaches at those corners.
fn corner_cut(dex: &mut Dexel, a: Point3, b: Point3, r: f64) {
    if !(a.is_finite() && b.is_finite() && r.is_finite() && r > 0.0) || dex.nx == 0 || dex.ny == 0 {
        return;
    }
    let (dx, dy, cell) = (b.x - a.x, b.y - a.y, dex.cell);
    let z_at = |t: f64| a.z + (b.z - a.z) * t;
    // The height comes from the steel's own reach. A corner that only
    // the slack reaches reads the height where the disc touches it.
    let corner_z = |x: f64, y: f64| match reach(x - a.x, y - a.y, dx, dy, r) {
        Some((t0, t1)) => Some(z_at(t0).min(z_at(t1))),
        None => reach(x - a.x, y - a.y, dx, dy, r + EDGE_SLACK).map(|(t0, t1)| z_at(0.5 * (t0 + t1))),
    };
    // Cells inside the segment's box grown by `r`, clamped to the grid:
    // each candidate still faces the corner test.
    let first = |lo: f64, o: f64| ((lo - o) / cell).floor().max(0.0);
    let last = |hi: f64, o: f64, n: usize| ((hi - o) / cell).floor().clamp(0.0, n as f64 - 1.0);
    let (lo_x, hi_x) = (first(a.x.min(b.x) - r, dex.x0), last(a.x.max(b.x) + r, dex.x0, dex.nx));
    let (lo_y, hi_y) = (first(a.y.min(b.y) - r, dex.y0), last(a.y.max(b.y) + r, dex.y0, dex.ny));
    if lo_x > hi_x || lo_y > hi_y {
        return;
    }
    // Both ends are whole numbers inside the grid.
    let (lo_x, hi_x, lo_y, hi_y) = (lo_x as usize, hi_x as usize, lo_y as usize, hi_y as usize);
    for iy in lo_y..=hi_y {
        let (y0, y1) = (dex.y0 + iy as f64 * cell, dex.y0 + (iy + 1) as f64 * cell);
        for ix in lo_x..=hi_x {
            let (x0, x1) = (dex.x0 + ix as f64 * cell, dex.x0 + (ix + 1) as f64 * cell);
            let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| corner_z(x, y));
            let mut z = f64::NEG_INFINITY;
            for c in corners {
                match c {
                    Some(c) => z = z.max(c),
                    None => {
                        z = f64::NAN;
                        break;
                    }
                }
            }
            // `lower` never writes a NaN: an uncovered cell keeps its stock.
            dex.lower(ix + iy * dex.nx, z);
        }
    }
}

#[cfg(test)]
#[path = "sure_tests.rs"]
mod tests;
