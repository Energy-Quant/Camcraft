//! XY index of a history's cuts (#7307).
//! Provenance: a uniform grid, the same broad-phase idea as the exact
//! read's tiles (`carry_exact`), sized for this hold check.
//!
//! A region classification and a column read used to walk every cut.
//! A close nest splits into hundreds of regions, so a long program spent
//! the hold-check budget and the post was held as "could not be judged".
//! One query now reads the cuts whose XY bounds can meet it. A cut with
//! no finite XY bound is read by every query: skipping it could change
//! the verdict. Paying that count, and walking the same cuts, never
//! reports a region clear by leaving a cut unread.

use std::sync::{Arc, RwLock};

use super::carry_boundary_prune::cut_current_bounds;
use super::carry_history::{Cut, History, Span};

/// First cell size, mm. Grown so the grid stays at most [`MAX_CELLS`].
const CELL_MM: f64 = 2.0;
const MAX_CELLS: usize = 4096;
/// A cut that covers more cells than this is read by every query.
const MAX_CUT_CELLS: usize = 64;
/// A point query is opened by this much so a cut stored on a cell edge is seen.
const POINT_PAD: f64 = 1e-9;

/// Rebuilt when `cuts.len` changes. A clone starts empty: two histories
/// must not share a cache after one of them appends a cut.
#[derive(Debug)]
pub(super) struct ReachCache(RwLock<Option<(usize, Arc<CutIndex>)>>);

impl Default for ReachCache {
    fn default() -> Self {
        Self(RwLock::new(None))
    }
}

impl Clone for ReachCache {
    fn clone(&self) -> Self {
        Self::default()
    }
}

#[derive(Debug)]
struct CutIndex {
    x0: f64,
    y0: f64,
    cell: f64,
    nx: usize,
    ny: usize,
    buckets: Vec<Vec<usize>>,
    always: Vec<usize>,
    reaches: Vec<[f64; 4]>,
}

impl CutIndex {
    fn build(cuts: &[Cut]) -> Self {
        let reaches: Vec<[f64; 4]> = cuts.iter().map(Cut::reach).collect();
        let boxes: Vec<Option<(f64, f64, f64, f64)>> = cuts.iter().map(insertion_box).collect();
        let mut gx0 = f64::INFINITY;
        let mut gy0 = f64::INFINITY;
        let mut gx1 = f64::NEG_INFINITY;
        let mut gy1 = f64::NEG_INFINITY;
        for (x0, x1, y0, y1) in boxes.iter().flatten().copied() {
            gx0 = gx0.min(x0);
            gy0 = gy0.min(y0);
            gx1 = gx1.max(x1);
            gy1 = gy1.max(y1);
        }
        if !gx0.is_finite() {
            return Self {
                x0: 0.0,
                y0: 0.0,
                cell: CELL_MM,
                nx: 1,
                ny: 1,
                buckets: vec![Vec::new()],
                always: (0..cuts.len()).collect(),
                reaches,
            };
        }
        let span_x = (gx1 - gx0).max(CELL_MM);
        let span_y = (gy1 - gy0).max(CELL_MM);
        let cell = fit_cell(span_x, span_y);
        let nx = cells_across(span_x, cell);
        let ny = cells_across(span_y, cell);
        let mut buckets = vec![Vec::new(); nx.saturating_mul(ny)];
        let mut always = Vec::new();
        for (i, bounds) in boxes.iter().enumerate() {
            let Some((x0, x1, y0, y1)) = *bounds else {
                always.push(i);
                continue;
            };
            let (ix0, ix1) = (cell_index(x0, gx0, cell, nx), cell_index(x1, gx0, cell, nx));
            let (iy0, iy1) = (cell_index(y0, gy0, cell, ny), cell_index(y1, gy0, cell, ny));
            let ncells = (ix1 + 1 - ix0).saturating_mul(iy1 + 1 - iy0);
            if ncells > MAX_CUT_CELLS {
                always.push(i);
                continue;
            }
            for iy in iy0..=iy1 {
                for ix in ix0..=ix1 {
                    buckets[iy * nx + ix].push(i);
                }
            }
        }
        Self {
            x0: gx0,
            y0: gy0,
            cell,
            nx,
            ny,
            buckets,
            always,
            reaches,
        }
    }

    /// Cut indices whose bounds can meet the box. `newest_first` matches
    /// `classify_region` (`cuts.iter().rev()`); oldest-first matches `spans`.
    fn ids(&self, x0: f64, x1: f64, y0: f64, y1: f64, newest_first: bool) -> Vec<usize> {
        let n = self.reaches.len();
        if !x0.is_finite() || !x1.is_finite() || !y0.is_finite() || !y1.is_finite() {
            let mut all: Vec<usize> = (0..n).collect();
            if newest_first {
                all.reverse();
            }
            return all;
        }
        let (xa, xb) = (x0.min(x1), x0.max(x1));
        let (ya, yb) = (y0.min(y1), y0.max(y1));
        let mut ids = self.always.clone();
        let grid_x1 = self.x0 + self.nx as f64 * self.cell;
        let grid_y1 = self.y0 + self.ny as f64 * self.cell;
        if xb >= self.x0 && xa <= grid_x1 && yb >= self.y0 && ya <= grid_y1 {
            let ix0 = cell_index(xa, self.x0, self.cell, self.nx);
            let ix1 = cell_index(xb, self.x0, self.cell, self.nx);
            let iy0 = cell_index(ya, self.y0, self.cell, self.ny);
            let iy1 = cell_index(yb, self.y0, self.cell, self.ny);
            for iy in iy0..=iy1 {
                for ix in ix0..=ix1 {
                    ids.extend_from_slice(&self.buckets[iy * self.nx + ix]);
                }
            }
        }
        if newest_first {
            ids.sort_unstable_by(|a, b| b.cmp(a));
        } else {
            ids.sort_unstable();
        }
        ids.dedup();
        ids
    }
}

impl History {
    fn index(&self) -> Arc<CutIndex> {
        let len = self.cuts.len();
        let mut slot = self
            .reach_cache
            .0
            .write()
            .unwrap_or_else(|poison| poison.into_inner());
        if let Some((n, idx)) = slot.as_ref()
            && *n == len
        {
            return Arc::clone(idx);
        }
        let idx = Arc::new(CutIndex::build(&self.cuts));
        *slot = Some((len, Arc::clone(&idx)));
        idx
    }

    /// Newest-first indices of cuts that can meet `[x0, x1] × [y0, y1]`.
    pub(super) fn region_cut_ids(&self, x0: f64, x1: f64, y0: f64, y1: f64) -> Vec<usize> {
        if self.cuts.is_empty() {
            return Vec::new();
        }
        self.index().ids(x0, x1, y0, y1, true)
    }
}

/// [`History::spans`] over the cuts that can reach `(x, y)`.
pub(super) fn spans_reaching(h: &History, x: f64, y: f64) -> Result<Vec<Span>, String> {
    if h.cuts.is_empty() {
        return h.spans_among(x, y, None);
    }
    let index = h.index();
    let ids = index.ids(
        x - POINT_PAD,
        x + POINT_PAD,
        y - POINT_PAD,
        y + POINT_PAD,
        false,
    );
    h.spans_among(x, y, Some((&ids, &index.reaches)))
}

/// XY box a cut can affect: the union of [`Cut::reach`] and
/// [`cut_current_bounds`]. `None` when that box is not finite — the
/// caller then reads the cut for every query.
fn insertion_box(cut: &Cut) -> Option<(f64, f64, f64, f64)> {
    let r = cut.reach();
    let (lo, hi) = cut_current_bounds(cut);
    let x0 = r[0].min(lo.x);
    let x1 = r[1].max(hi.x);
    let y0 = r[2].min(lo.y);
    let y1 = r[3].max(hi.y);
    if [x0, x1, y0, y1].iter().all(|v| v.is_finite()) && x0 <= x1 && y0 <= y1 {
        Some((x0, x1, y0, y1))
    } else {
        None
    }
}

fn fit_cell(span_x: f64, span_y: f64) -> f64 {
    let mut cell = CELL_MM;
    for _ in 0..40 {
        let nx = (span_x / cell).ceil().max(1.0);
        let ny = (span_y / cell).ceil().max(1.0);
        if nx <= MAX_CELLS as f64 && ny <= MAX_CELLS as f64 && nx * ny <= MAX_CELLS as f64 {
            return cell;
        }
        cell *= 2.0;
    }
    cell
}

fn cells_across(span: f64, cell: f64) -> usize {
    (span / cell).ceil().max(1.0).min(MAX_CELLS as f64) as usize
}

fn cell_index(v: f64, origin: f64, cell: f64, n: usize) -> usize {
    let i = ((v - origin) / cell).floor();
    if i <= 0.0 {
        0
    } else if i >= n as f64 {
        n - 1
    } else {
        i as usize
    }
}
