//! An exact point-location index over a sliced `Region` (#3615, #7515): a
//! Y-bucket grid over the region's own edges that answers material membership
//! with the same arithmetic, in the same order, as `Region::contains` - bit
//! for bit - while a query reads only the edges listed in the bucket of its
//! Y. The even-odd (ray-crossing) point-in-polygon rule and the uniform-grid
//! broad phase are standard computational-geometry practice; no HSMWorks
//! material is used.

use crate::geo2d::{Point2, Region};

/// About this many edges share one bucket (#7515: the bucket count is a
/// cost choice only, never a verdict).
const EDGES_PER_BUCKET: usize = 8;

/// The most bucket slots the grid may hold for each edge before it is made
/// coarser: a long edge is listed in every bucket that it spans.
const SLOTS_PER_EDGE: usize = 6;

/// A Y-bucket edge index over one region. An edge is `pts[i] -> pts[(i + 1)
/// % n]` of one loop, read from the region itself, so the index keeps no
/// copy of a point (#7515: the Y-slab index it replaces kept every edge, its
/// Y bounds and `usize` slab lists - 133 bytes for each edge on a relief).
/// The buckets are a broad phase only: every listed edge is tested with the
/// source's exact half-open test.
pub(super) struct SliceIndex {
    /// The least `ylo` and the greatest `yhi` of the edges that can cross.
    y0: f64,
    y1: f64,
    /// Buckets per unit of Y; 0 when there is one bucket.
    scale: f64,
    buckets: usize,
    /// Bucket `k`'s edges are `slots[start[k]..start[k + 1]]`.
    start: Vec<u32>,
    /// `(loop, point)`: the edge from that point to the next one of its loop.
    slots: Vec<(u32, u32)>,
}

/// A cached slice with its index, so the cached `Region` is not scanned again
/// on every point query (M2.5 E: `surface` probes thousands of slices).
pub(super) struct IndexedSlice {
    region: Region,
    index: SliceIndex,
}

impl IndexedSlice {
    /// `None` when the region is too large for the index's `u32` slots
    /// (#7515): the caller reads it as a failed slice, which fails closed.
    pub(super) fn new(region: Region) -> Option<Self> {
        let index = SliceIndex::new(&region)?;
        Some(Self { region, index })
    }

    pub(super) fn region(&self) -> &Region {
        &self.region
    }

    /// Exactly [`Region::contains`] for the same point.
    pub(super) fn contains(&self, q: Point2) -> bool {
        self.index.contains(&self.region, q)
    }
}

/// The source's half-open Y span of an edge, `[ylo, yhi)`: empty for a
/// horizontal edge and for a NaN-bounded one, which never cross.
fn span(a: Point2, b: Point2) -> (f64, f64) {
    if a.y <= b.y { (a.y, b.y) } else { (b.y, a.y) }
}

/// Every edge of `region` as the source walks it: loop `l`, point `i`, from
/// `pts[i]` to `pts[(i + 1) % n]`, with a span that can cross.
fn edges(region: &Region) -> impl Iterator<Item = (usize, usize, Point2, Point2)> + '_ {
    region.loops().iter().enumerate().flat_map(|(l, lp)| {
        let pts = lp.points();
        let n = if pts.len() < 2 { 0 } else { pts.len() };
        (0..n).filter_map(move |i| {
            let (a, b) = (*pts.get(i)?, *pts.get((i + 1) % n)?);
            let (ylo, yhi) = span(a, b);
            (ylo < yhi).then_some((l, i, a, b))
        })
    })
}

impl SliceIndex {
    /// The index of `region`; `None` when its slots or its loop and point
    /// numbers do not fit `u32`.
    pub(super) fn new(region: &Region) -> Option<Self> {
        Self::within(region, u32::MAX as usize, EDGES_PER_BUCKET)
    }

    /// [`Self::new`] with at most `limit` slots in place of `u32::MAX`, and
    /// about `per` edges to a bucket (the tests vary both).
    fn within(region: &Region, limit: usize, per: usize) -> Option<Self> {
        let (mut count, mut y0, mut y1) = (0usize, f64::INFINITY, f64::NEG_INFINITY);
        for (_, _, a, b) in edges(region) {
            let (ylo, yhi) = span(a, b);
            count += 1;
            y0 = y0.min(ylo);
            y1 = y1.max(yhi);
        }
        let mut buckets = (count / per.max(1)).max(1);
        loop {
            let scale = buckets as f64 / (y1 - y0);
            let scale = if buckets > 1
                && y0.is_finite()
                && y1.is_finite()
                && scale.is_finite()
                && scale > 0.0
            {
                scale
            } else {
                0.0
            };
            let mut index = Self {
                y0,
                y1,
                scale,
                buckets: if scale > 0.0 { buckets } else { 1 },
                start: Vec::new(),
                slots: Vec::new(),
            };
            let mut listed = vec![0usize; index.buckets];
            for (_, _, a, b) in edges(region) {
                let (ylo, yhi) = span(a, b);
                for c in listed
                    .get_mut(index.bucket(ylo)..=index.bucket(yhi))
                    .unwrap_or_default()
                {
                    *c += 1;
                }
            }
            let total: usize = listed.iter().sum();
            if index.buckets > 1 && total > SLOTS_PER_EDGE * count + 64 {
                buckets = (index.buckets / 4).max(1);
                continue;
            }
            if total > limit {
                return None;
            }
            index.fill(region, &listed, total, limit)?;
            return Some(index);
        }
    }

    /// The bucket of `y`, never decreasing as `y` grows: `y - y0` and the
    /// product with a positive scale are each correctly rounded, so they
    /// keep the order, and so do the floor and the clamp. An edge listed
    /// from the bucket of its `ylo` to that of its `yhi` is thus listed in
    /// the bucket of every Y of its span.
    fn bucket(&self, y: f64) -> usize {
        let t = (y - self.y0) * self.scale;
        if t.is_nan() || t <= 0.0 {
            0
        } else if t >= self.buckets as f64 {
            self.buckets - 1
        } else {
            (t as usize).min(self.buckets - 1)
        }
    }

    /// Lists each edge once in every bucket of its span, in the source's
    /// order; `None` when a slot offset passes `limit` or a loop or point
    /// number does not fit `u32`.
    fn fill(&mut self, region: &Region, per: &[usize], total: usize, limit: usize) -> Option<()> {
        let fits = |v: usize| (v <= limit).then(|| u32::try_from(v).ok()).flatten();
        let number = |v: usize| u32::try_from(v).ok();
        let mut start = Vec::with_capacity(per.len() + 1);
        let mut at = 0usize;
        start.push(0);
        for &c in per {
            at += c;
            start.push(fits(at)?);
        }
        let mut next: Vec<usize> = start.iter().map(|&s| s as usize).collect();
        let mut slots = vec![(0u32, 0u32); total];
        for (l, i, a, b) in edges(region) {
            let (ylo, yhi) = span(a, b);
            let slot = (number(l)?, number(i)?);
            for k in self.bucket(ylo)..=self.bucket(yhi) {
                let n = next.get_mut(k)?;
                *slots.get_mut(*n)? = slot;
                *n += 1;
            }
        }
        self.start = start;
        self.slots = slots;
        Some(())
    }

    /// The source test over the edges listed in the query's bucket, with the
    /// same crossing arithmetic, in the same order within each edge. Every
    /// edge whose span holds `q.y` is listed in that bucket once, and a
    /// listed edge whose span does not hold it fails the test, so the XOR
    /// runs over exactly the source's crossing set; parity is associative.
    pub(super) fn contains(&self, region: &Region, q: Point2) -> bool {
        // The source counts no crossing for a non-finite Y, nor below the
        // least or at the greatest edge bound.
        if !(q.y.is_finite() && q.y >= self.y0 && q.y < self.y1) {
            return false;
        }
        let k = self.bucket(q.y);
        let (Some(&s), Some(&e)) = (self.start.get(k), self.start.get(k + 1)) else {
            return false;
        };
        let loops = region.loops();
        let mut inside = false;
        for &(l, i) in self.slots.get(s as usize..e as usize).unwrap_or_default() {
            let Some(pts) = loops.get(l as usize).map(|l| l.points()) else {
                continue;
            };
            let (i, n) = (i as usize, pts.len());
            let (Some(&a), Some(&b)) = (pts.get(i), pts.get((i + 1) % n.max(1))) else {
                continue;
            };
            let (ylo, yhi) = span(a, b);
            if q.y >= ylo && q.y < yhi {
                let x_at = a.x + (q.y - a.y) * (b.x - a.x) / (b.y - a.y);
                if q.x < x_at {
                    inside = !inside;
                }
            }
        }
        inside
    }
}

#[cfg(test)]
#[path = "slice_index_tests.rs"]
mod tests;
