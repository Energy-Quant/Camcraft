//! #4648, point 2: the ring set of the kernel 2D Pocket on a closed pocket
//! with an island is the old planner's for each start side. Inside cuts
//! the rings of the distance from the island and the outer wall last;
//! Outside cuts the rings of the distance from the outer wall and the
//! island wall last. The comparison is at the plan: the cuts of the
//! kernel's first level against the passes of the old ring plan
//! (`level_ring_plan`) of the same area. Each kernel cut lies on the old
//! passes in the same direction, and each old pass point lies on a kernel
//! cut, except a link of the old passes from one cut to another (the old
//! planner joins rings into one pass; the kernel links in its link stage,
//! `docs/decisions/4648-island-rings.md`).
//! Provenance: our own design record (#4024, L7 "a move that migrates
//! keeps its output"); no vendor material consulted.

use camcraft_motion::geo2d::Point2;

use super::move_compare::{TOL, ring_cases};

/// The cases of the move comparison whose ring set this file pins: a
/// closed pocket with an island, Inside or Outside (Auto keeps the rings
/// of all walls, the old core-first plan).
pub fn rings_of_the_old_set(n: &str) -> bool {
    n.starts_with("pocket with an island") && !n.ends_with(" Auto")
}

type Seg = (Point2, Point2);

fn segs(paths: &[Vec<Point2>]) -> Vec<Seg> {
    paths.iter().flat_map(|p| p.windows(2).map(|w| (w[0], w[1]))).collect()
}

fn dist(a: Point2, b: Point2) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

fn seg_dist(p: Point2, (a, b): Seg) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    dist(p, Point2::new(a.x + t * dx, a.y + t * dy))
}

/// The nearest segment of `s` to `p`, and its distance.
fn nearest(p: Point2, s: &[Seg]) -> Option<(f64, Seg)> {
    s.iter().map(|&g| (seg_dist(p, g), g)).min_by(|x, y| x.0.total_cmp(&y.0))
}

fn mid((a, b): Seg) -> Point2 {
    Point2::new(0.5 * (a.x + b.x), 0.5 * (a.y + b.y))
}

/// The breaches of the kernel cuts `new` against the old passes `old`.
fn breaches(old: &[Vec<Point2>], new: &[Vec<Point2>]) -> Vec<String> {
    let (o, k) = (segs(old), segs(new));
    let mut out = Vec::new();
    let on = |p: Point2, s: &[Seg]| nearest(p, s).is_some_and(|(d, _)| d <= TOL);
    for g in &k {
        let m = mid(*g);
        match nearest(m, &o) {
            Some((d, _)) if d > TOL => out.push(format!("the kernel cuts ({:.3}, {:.3}), {d:.4} off the old passes", m.x, m.y)),
            Some((_, (a, b))) if (b.x - a.x) * (g.1.x - g.0.x) + (b.y - a.y) * (g.1.y - g.0.y) < 0.0 => {
                out.push(format!("the kernel cuts ({:.3}, {:.3}) against the old direction", m.x, m.y));
            }
            Some(_) => {}
            None => out.push("the old plan has no pass".into()),
        }
    }
    for g in &o {
        let cut = on(g.0, &k) && on(g.1, &k);
        if cut && !on(mid(*g), &k) {
            // A link of the old pass from one cut to the next.
            continue;
        }
        if let Some(p) = [g.0, mid(*g), g.1].into_iter().find(|p| !on(*p, &k)) {
            out.push(format!("the old plan cuts ({:.3}, {:.3}), off the kernel cuts", p.x, p.y));
        }
    }
    out
}

#[test]
fn the_kernel_pocket_with_an_island_cuts_the_rings_of_the_old_planner() {
    use super::fixture::{R, pocket_params};
    use super::k6_pocket::{closed, island_pocket};
    use camcraft_motion::machining2d::{PassStart, PocketStrategy, level_ring_plan};
    let center = island_pocket().offset(-R).expect("the cutter-centre area");
    let mut bad = Vec::new();
    let mut seen = 0;
    for climb in [true, false] {
        for c in ring_cases(rings_of_the_old_set, climb) {
            let strategy = if c.name.contains("OffsetRings") { PocketStrategy::OffsetRings } else { PocketStrategy::Waterline };
            let start = if c.name.ends_with("Inside") { PassStart::Inside } else { PassStart::Outside };
            let mut p = pocket_params(strategy);
            p.climb = climb;
            // The old ring step: load x diameter for OffsetRings (`tiling_step`).
            let step = if strategy == PocketStrategy::OffsetRings { p.optimal_load * p.tool_diameter } else { p.stepover };
            let (old, _) = level_ring_plan(&center, R, step, climb, strategy, &closed(start)).expect("the old ring plan");
            let new: Vec<Vec<Point2>> = c
                .cuts
                .iter()
                .map(|cu| {
                    let mut v: Vec<Point2> = cu.pts().iter().map(|q| q.at()).collect();
                    if let (true, Some(f)) = (cu.closed(), v.first().copied()) {
                        v.push(f);
                    }
                    v
                })
                .collect();
            assert!(new.len() > 4, "{}: the kernel cuts rings: {}", c.name, new.len());
            seen += 1;
            bad.extend(breaches(&old, &new).into_iter().take(4).map(|b| format!("{} (climb {climb}): {b}", c.name)));
        }
    }
    // Sync 4 (#4881): the Outside start of the closed pocket is refused by
    // the helix rule of a1, by name (`move_compare::built` checks each of
    // the 4 refusals); #7494 puts it back (8 cases).
    assert_eq!(seen, 4, "Waterline and OffsetRings, Inside, climb and conventional; Outside is refused by the helix");
    assert!(bad.is_empty(), "the kernel's ring set differs from the old planner's:\n{}", bad.join("\n"));
}
