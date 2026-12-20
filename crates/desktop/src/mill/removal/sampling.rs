//! Sub-cell gaps in horizontal face boundaries, using CamCraft feature edges and segment distance.
use crate::surfaces::Part;
use camcraft_geometry::geo2d::{Point2, segment_gap};

const MAX_PAIRS: usize = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Detail {
    NoHint,
    Narrow {
        body: usize,
        face: usize,
        gap_mm: f64,
    },
    Incomplete,
}

// Require overlapping spans: adjacent short chords along a curve are not a thin wall.
fn parallel_gap([a, b]: [Point2; 2], [c, d]: [Point2; 2]) -> Option<f64> {
    let (ux, uy) = (b.x - a.x, b.y - a.y);
    let (vx, vy) = (d.x - c.x, d.y - c.y);
    let length = ux.hypot(uy);
    let other = vx.hypot(vy);
    if length == 0. || other == 0. || (ux * vy - uy * vx).abs() > 1e-6 * length * other {
        return None;
    }
    let along = |p: Point2| ((p.x - a.x) * ux + (p.y - a.y) * uy) / length;
    let (s, t) = (along(c), along(d));
    if s.max(t).min(length) <= s.min(t).max(0.) {
        return None;
    }
    let gap = segment_gap(a, b, c, d);
    (gap > 0.).then_some(gap)
}

pub(super) fn inspect(part: &Part, pitch: f64) -> Detail {
    let mut remaining = MAX_PAIRS;
    for (index, face) in part.faces.iter().enumerate() {
        if (face.normal[2].abs() - 1.).abs() > 1e-10 {
            continue;
        }
        let edges = part.outline(index);
        if edges.is_empty() || !edges.len().is_multiple_of(2) {
            return Detail::Incomplete;
        }
        let xy = |p: [f32; 3]| Point2::new(f64::from(p[0]), f64::from(p[1]));
        let mut pairs = edges.as_chunks::<2>().0.iter();
        while let Some(edge) = pairs.next() {
            let a = edge.map(xy);
            for other in pairs.clone() {
                let Some(next) = remaining.checked_sub(1) else {
                    return Detail::Incomplete;
                };
                remaining = next;
                if let Some(gap_mm) = parallel_gap(a, other.map(xy))
                    && gap_mm < pitch
                {
                    return Detail::Narrow {
                        body: face.body.saturating_add(1),
                        face: index.saturating_add(1),
                        gap_mm,
                    };
                }
            }
        }
    }
    Detail::NoHint
}
