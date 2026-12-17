//! The flat circles of the exact helix entry (#4895 step a1, #7437): after
//! each helix the tool cuts one full circle of the helix radius on the
//! floor. Sync 4 of `side/path-kernel` (#4881) reads them to name the
//! verifier crossings that they make with later cuts (#7494).
//! Provenance: our own design record (`docs/decisions/4895-a1-exact-helix.md`);
//! circle through three points from plane geometry.

use camcraft_motion::cl::{MoveKind, Toolpath};
use camcraft_motion::geo2d::Point2;

/// The centre and radius of the circle through three points.
fn circle3(a: Point2, b: Point2, c: Point2) -> Option<(Point2, f64)> {
    let d = 2.0 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    if d.abs() < 1e-9 {
        return None;
    }
    let (a2, b2, c2) = (a.x * a.x + a.y * a.y, b.x * b.x + b.y * b.y, c.x * c.x + c.y * c.y);
    let o = Point2::new((a2 * (b.y - c.y) + b2 * (c.y - a.y) + c2 * (a.y - b.y)) / d, (a2 * (c.x - b.x) + b2 * (a.x - c.x) + c2 * (b.x - a.x)) / d);
    Some((o, (a.x - o.x).hypot(a.y - o.y)))
}

/// The flat circles of a1 (#7437): after each helix (a run of descending
/// moves about one centre) the tool cuts one full circle of the helix
/// radius on the floor. One range of moves for each helix of `path` (an
/// empty range when no flat circle follows it).
pub fn flat_circles(path: &Toolpath) -> Vec<std::ops::Range<usize>> {
    let m = &path.moves;
    let desc = |k: usize| m[k].kind != MoveKind::Rapid && m[k].to.z < m[k].from.z - 1e-9 && (m[k].to.x - m[k].from.x).hypot(m[k].to.y - m[k].from.y) > 1e-6;
    let xy = |p: camcraft_motion::geometry::Point3| Point2::new(p.x, p.y);
    let mut out = Vec::new();
    let mut i = 0;
    while i < m.len() {
        if !desc(i) {
            i += 1;
            continue;
        }
        let s = i;
        while i < m.len() && desc(i) {
            i += 1;
        }
        if i - s < 3 {
            continue;
        }
        // Three points of the helix far apart on its circle (a helix of
        // whole turns comes back over its start): its start, the point
        // farthest from it, and the point farthest off the chord between.
        let a = xy(m[s].from);
        let far = |f: &dyn Fn(Point2) -> f64| (s..i).map(|k| xy(m[k].to)).max_by(|p, q| f(*p).total_cmp(&f(*q)));
        let Some(b) = far(&|p: Point2| (p.x - a.x).hypot(p.y - a.y)) else { continue };
        let Some(c3) = far(&|p: Point2| ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)).abs()) else { continue };
        let Some((c, r)) = circle3(a, b, c3) else { continue };
        let z = m[i - 1].to.z;
        let on = |p: Point2| ((p.x - c.x).hypot(p.y - c.y) - r).abs() <= 1e-3;
        let f = i;
        while i < m.len() && m[i].kind == MoveKind::Feed && (m[i].from.z - z).abs() <= 1e-9 && (m[i].to.z - z).abs() <= 1e-9 && on(xy(m[i].from)) && on(xy(m[i].to)) {
            i += 1;
        }
        out.push(f..i);
    }
    out
}
