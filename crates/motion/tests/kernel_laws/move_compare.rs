//! #4634: the old-against-new move comparison at the motion level. The
//! rings that a toolpath cuts are read back from its moves, as pathkernel
//! curves: a closed ring is a run of level feeds that comes back to its
//! start, and its exact circle is a ring of arc moves about one centre.
//! Each ring of the old planner must have its partner in the kernel's
//! path, with the same form (the closed flag and the exact circle, through
//! `kit_geo::form_gap` of PR #4633), the same direction, its arcs cut as
//! arcs, and its place within `TOL` (the Hausdorff gap read at the
//! vertices, and the depth). The readings tables (`laws_pockets`,
//! `k6_pocket`) do not see a lost closing move or an arc cut as chords.
//! Provenance: our own design record (#4024, L7 "a move that migrates
//! keeps its output"); no vendor material consulted.

use camcraft_motion::cl::{Move, MoveKind, Toolpath};
use camcraft_motion::pathkernel::guide::{Circle, Curve, Family};
use camcraft_motion::pathkernel::{PlanePoint, Point2};

use super::kit_geo::{curve_gap, dist, form_gap};
use super::place_gap::{Elem, island_auto, place_gap};

/// The place gap that the old and the new ring can have.
pub const TOL: f64 = 0.01;
/// The place gap (mm) up to which an old ring and its kernel partner are
/// one ring, whose directions compare: half the ring step of the cases.
pub const SAME_RING: f64 = 1.0;
/// Two points nearer than this are one point; a level move climbs less.
const NEAR: f64 = 1e-3;

/// A ring or an open piece of a toolpath, read back from its moves.
pub struct Piece {
    pub curve: Curve,
    /// Its moves as lines and exact arcs, for the place gap.
    pub elems: Vec<Elem>,
    /// The count of arc moves in the piece.
    pub arcs: usize,
    /// The index range of its moves in the toolpath.
    pub moves: std::ops::Range<usize>,
}

fn level_feed(m: &Move) -> bool {
    m.kind == MoveKind::Feed && (m.to.z - m.from.z).abs() <= 1e-6
}

fn from_xy(m: &Move) -> Point2 {
    Point2::new(m.from.x, m.from.y)
}

fn to_xy(m: &Move) -> Point2 {
    Point2::new(m.to.x, m.to.y)
}

/// The sagitta (mm) of the chords that read an arc move: a tenth of `TOL`.
/// A fixed angle step reads its own chord as a gap: 10 degrees at radius
/// 12 mm is a sagitta of 0.046 mm, over `TOL` against an old ring of fine
/// chords on the same circle (#4648).
const ARC_SAG: f64 = TOL / 10.0;

/// The points inside the arc move `e`, so close that each chord is within
/// [`ARC_SAG`] of the arc: the polyline reads the arc and not its chord.
fn arc_points(e: &Elem) -> Vec<Point2> {
    let Elem::Arc { r, sweep, .. } = *e else { return Vec::new() };
    let step = if r > ARC_SAG { 2.0 * (1.0 - ARC_SAG / r).acos() } else { std::f64::consts::PI };
    let n = (sweep.abs() / step).ceil().max(2.0) as u32;
    (1..n).map(|k| e.at(f64::from(k) / f64::from(n))).collect()
}

/// The piece of the moves `run` of `path`: their points (an arc gives its
/// inner points too), closed when `closed` (the end point is the start).
fn piece(path: &Toolpath, run: std::ops::Range<usize>, closed: bool) -> Option<Piece> {
    let ms = &path.moves[run.clone()];
    let first = ms.first()?;
    let z = first.from.z;
    let elems: Vec<Elem> = ms.iter().map(Elem::of).collect();
    let mut pts = vec![from_xy(first)];
    for (m, e) in ms.iter().zip(&elems) {
        pts.extend(arc_points(e));
        pts.push(to_xy(m));
    }
    if closed {
        pts.pop();
    }
    let arcs = ms.iter().filter(|m| m.arc.is_some()).count();
    let circle = ms.first().and_then(|m| m.arc).filter(|_| closed && arcs == ms.len()).and_then(|a| {
        let r = dist(from_xy(first), a.center);
        let one = ms.iter().all(|m| m.arc.is_some_and(|b| dist(b.center, a.center) <= NEAR) && (dist(to_xy(m), a.center) - r).abs() <= NEAR);
        one.then(|| Circle::new(a.center, r).ok()).flatten()
    });
    let pts: Vec<PlanePoint> = pts.into_iter().map(|p| PlanePoint::new(p, z)).collect::<Result<_, _>>().ok()?;
    let curve = Curve::new(pts, circle, closed, 0, Family::Ring).ok()?;
    Some(Piece { curve, elems, arcs, moves: run })
}

/// The rings (closed) and the open pieces of `path`. A run is a chain of
/// level feeds; in a run, each first return to a point at least three
/// moves later closes a ring, and the moves between two rings (a lead, a
/// link at depth) are an open piece.
pub fn pieces(path: &Toolpath) -> (Vec<Piece>, Vec<Piece>) {
    let (mut rings, mut open) = (Vec::new(), Vec::new());
    let moves = &path.moves;
    let mut i = 0;
    while i < moves.len() {
        if !level_feed(&moves[i]) {
            i += 1;
            continue;
        }
        let mut end = i + 1;
        while end < moves.len() && level_feed(&moves[end]) && moves[end].from == moves[end - 1].to && (moves[end].from.z - moves[i].from.z).abs() <= 1e-6 {
            end += 1;
        }
        let mut free = i;
        let mut s = i;
        while s < end {
            let start = from_xy(&moves[s]);
            match (s + 2..end).find(|&j| dist(to_xy(&moves[j]), start) <= NEAR) {
                Some(j) => {
                    if free < s {
                        open.extend(piece(path, free..s, false));
                    }
                    rings.extend(piece(path, s..j + 1, true));
                    s = j + 1;
                    free = s;
                }
                None => s += 1,
            }
        }
        if free < end {
            open.extend(piece(path, free..end, false));
        }
        i = end;
    }
    (rings, open)
}

/// Twice the signed area of a closed curve (> 0 counter-clockwise).
fn area2(c: &Curve) -> f64 {
    let p = c.pts();
    (0..p.len()).map(|i| {
        let (a, b) = (p[i].at(), p[(i + 1) % p.len()].at());
        a.x * b.y - b.x * a.y
    }).sum()
}

fn depth(c: &Curve) -> f64 {
    c.pts().first().map_or(0.0, PlanePoint::depth)
}

/// The worst gap of the kernel path `new` against the old path `old`, and
/// where it is. Each old ring is matched to its nearest unused piece of
/// `new` at its depth (a ring, or an open piece when a closing move is
/// lost); then the form, the direction and the arcs of the pair count. A
/// ring of `new` with no old partner, or an old ring with none, is an
/// infinite gap.
pub fn move_gap(old: &Toolpath, new: &Toolpath) -> (f64, String) {
    let mut worst = (0.0, String::from("each ring"));
    for (g, what) in breaches(old, new) {
        if g > worst.0 {
            worst = (g, what);
        }
    }
    worst
}

/// Each gap of [`move_gap`], in the order of the old rings.
pub fn breaches(old: &Toolpath, new: &Toolpath) -> Vec<(f64, String)> {
    let (o, _) = pieces(old);
    let (nr, no) = pieces(new);
    let cand: Vec<&Piece> = nr.iter().chain(&no).collect();
    let mut used = vec![false; cand.len()];
    let mut out = Vec::new();
    let mut bad = |g: f64, what: String| out.push((g, what));
    for (i, a) in o.iter().enumerate() {
        let at = format!("old ring {i} (z {:.3}, moves {:?})", depth(&a.curve), a.moves);
        let near = cand
            .iter()
            .enumerate()
            .filter(|(j, b)| !used[*j] && (depth(&b.curve) - depth(&a.curve)).abs() <= NEAR)
            .map(|(j, b)| (curve_gap(&a.curve, &b.curve), j))
            .min_by(|x, y| x.0.total_cmp(&y.0));
        let Some((_, j)) = near else {
            bad(f64::INFINITY, format!("{at}: the kernel cuts no ring there"));
            continue;
        };
        used[j] = true;
        let b = cand[j];
        // The pair is chosen by the polylines; its place gap is the bound of
        // the true gap of the moves (`place_gap.rs`, PR #5237 review).
        let g = place_gap(&a.elems, &b.elems);
        match form_gap(&a.curve, &b.curve) {
            Err(what) => bad(f64::INFINITY, format!("{at}: {what}")),
            Ok(arc) => bad(g.max(arc), format!("{at}: the place")),
        }
        // The direction counts on a pair that is one ring (#4652): a pair
        // farther apart is two rings of two ring sets, a breach of the
        // place already, and their senses do not compare.
        if a.curve.closed() && b.curve.closed() && g <= SAME_RING && area2(&a.curve).signum() != area2(&b.curve).signum() {
            bad(f64::INFINITY, format!("{at}: the direction differs"));
        }
        if a.arcs > 0 && b.arcs == 0 {
            bad(f64::INFINITY, format!("{at}: the kernel cuts its {} arc(s) as chords", a.arcs));
        }
    }
    let more = nr.len().saturating_sub(used[..nr.len()].iter().filter(|u| **u).count());
    if more > 0 {
        bad(f64::INFINITY, format!("the kernel cuts {more} ring(s) that the old planner does not"));
    }
    out
}

/// One case of the comparison: its name, the material that the pocket
/// removes (the area of the pocket, or the stock less the part round a
/// part), the old path and the kernel's, and the cuts of the kernel's
/// first level plan, in order.
pub struct Case {
    pub name: String,
    pub cuts: Vec<camcraft_motion::pathkernel::guide::Curve>,
    pub material: camcraft_motion::geo2d::Region,
    pub old: Toolpath,
    pub new: Toolpath,
}

/// The old pocket and the kernel's, by name, for each case of #3752 whose
/// name `keep` takes (a case that the old planner refuses is left out).
/// Sync 4 (#4881): a closed pocket with the Outside start is refused by
/// the helix rule of a1 (`k6_pocket::closed_helix_refused`); it is checked
/// to be refused by name and left out, until #7494 puts its cut back.
/// An OffsetRings case compares the old rings with the kernel's rings
/// without its load stage (`docs/decisions/4648-kernel-pocket-arcs.md`):
/// the kernel Waterline at the ring step of OffsetRings. The load stage
/// (the spiral, the inserted rings) is the named difference, pinned by its
/// own laws (`k3_*`, `crates/pathkernel/tests/laws`).
pub fn cases(keep: impl Fn(&str) -> bool) -> Vec<(String, Toolpath, Toolpath)> {
    built(keep, true, true).into_iter().map(|c| (c.name, c.old, c.new)).collect()
}

/// The cases of [`cases`], climb or conventional (`climb`), each with the
/// kernel pocket as the op asks it (OffsetRings with its load stage).
pub fn cases_with(keep: impl Fn(&str) -> bool, climb: bool) -> Vec<Case> {
    built(keep, climb, false)
}

/// The cases of [`cases`], climb or conventional (`climb`), the kernel
/// OffsetRings without its load stage, with the cuts of that kernel plan.
pub fn ring_cases(keep: impl Fn(&str) -> bool, climb: bool) -> Vec<Case> {
    built(keep, climb, true)
}

/// The cases; with `rings_only`, the kernel side of an OffsetRings case is
/// the kernel Waterline at the OffsetRings ring step (load x diameter).
fn built(keep: impl Fn(&str) -> bool, climb: bool, rings_only: bool) -> Vec<Case> {
    use super::fixture::{band, parts, pocket_params, side, stock};
    use super::k6_pocket::{closed, closed_helix_refused, island_pocket, refused_by_the_helix, square_pocket};
    use camcraft_motion::machining2d::{CornerRelief, PassStart, PocketStrategy, StartSide, pocket_kernel_plans, pocket_on_kernel, pocket_started_on};
    use camcraft_motion::pathkernel::plan::Step;
    let starts = [("Inside", PassStart::Inside), ("Outside", PassStart::Outside), ("Auto", PassStart::Auto)];
    type Area = (String, camcraft_motion::geo2d::Region, fn(PassStart) -> StartSide);
    let mut areas: Vec<Area> =
        vec![("square pocket".into(), square_pocket(), closed), ("pocket with an island".into(), island_pocket(), closed)];
    for (n, part) in parts() {
        areas.push((n.into(), band(&part), side));
    }
    let mut out = Vec::new();
    for (name, area, s) in &areas {
        let material = if s(PassStart::Auto).stock.is_some() { stock().intersect(area).expect("material") } else { area.clone() };
        for strategy in [PocketStrategy::Waterline, PocketStrategy::OffsetRings] {
            for (sname, start) in starts {
                let n = format!("{name} {strategy:?} {sname}");
                if !keep(&n) {
                    continue;
                }
                let mut p = pocket_params(strategy);
                p.climb = climb;
                let mut k = p;
                if rings_only && strategy == PocketStrategy::OffsetRings {
                    k.strategy = PocketStrategy::Waterline;
                    k.stepover = p.optimal_load * p.tool_diameter;
                }
                if s(start).stock.is_none() && closed_helix_refused(start) {
                    refused_by_the_helix(&n, pocket_on_kernel(area, &k, &[], &s(start)));
                    continue;
                }
                let new = pocket_on_kernel(area, &k, &[], &s(start)).unwrap_or_else(|e| panic!("{n}: the kernel plans: {e}"));
                let Ok(old) = pocket_started_on(area, &p, &[], &CornerRelief::default(), &s(start)) else { continue };
                let plans = pocket_kernel_plans(area, &k, &[], &s(start)).unwrap_or_else(|e| panic!("{n}: the kernel plans: {e}"));
                let cuts = plans.levels.first().map_or_else(Vec::new, |(l, _, _)| {
                    l.plan.steps().iter().filter_map(|s| if let Step::Cut(c) = s { Some(c.curve().clone()) } else { None }).collect()
                });
                out.push(Case { name: n, cuts, material: material.clone(), old, new });
            }
        }
    }
    out
}

/// The old path of the one case `name`.
fn old_of(name: &str) -> Toolpath {
    cases(|n| n == name).pop().map(|c| c.1).unwrap_or_else(|| panic!("the case {name}"))
}

/// The cases where the kernel cuts the old planner's moves (#4634; the
/// OffsetRings cases by the ring step, #4648).
fn holds(n: &str) -> bool {
    n.starts_with("square pocket")
}

/// The gaps over `TOL` of each case, one line for each case: its worst gap
/// and the count of its breaches by kind.
pub fn read(cases: Vec<(String, Toolpath, Toolpath)>) -> Vec<String> {
    let kinds = ["closed flag", "exact circle", "direction", "chords", "no ring", "ring(s) that", "the place"];
    let mut bad = Vec::new();
    for (n, old, new) in cases {
        // Sync 4 (#4881): main's exact helix (a1, #7437) cuts a flat circle
        // on the floor after each helix entry; it is an entry move, not a
        // ring, and the old planner has none. It is read off here, and the
        // count of helices is printed (#7494 reads the entries again).
        let (new, helices) = super::k6_pocket::without_flat_circles(&n, &new);
        let (o, k) = (pieces(&old).0.len(), pieces(&new).0.len());
        let all = breaches(&old, &new);
        let (g, at) = move_gap(&old, &new);
        let count: Vec<String> = kinds
            .iter()
            .map(|w| (w, all.iter().filter(|b| b.0 > TOL && b.1.contains(w)).count()))
            .filter(|(_, c)| *c > 0)
            .map(|(w, c)| format!("{w} {c}"))
            .collect();
        eprintln!("{n}: rings old {o} kernel {k} (flat circles of {helices} helices read off), worst {g:.4} at {at}; {}", count.join(", "));
        if g > TOL {
            bad.push(format!("{n}: {g:.4} at {at}"));
        }
    }
    bad
}

#[test]
fn the_move_gap_of_an_old_pocket_with_itself_is_near_zero() {
    let old = old_of("pocket with an island Waterline Inside");
    let (rings, _) = pieces(&old);
    assert!(rings.len() > 2, "the old pocket cuts rings: {}", rings.len());
    assert!(rings.iter().any(|r| r.arcs > 0), "the old pocket cuts arcs round the island");
    let g = move_gap(&old, &old).0;
    assert!(g <= super::place_gap::EPS, "the read error only: {g}");
}

#[test]
fn an_opened_loop_breaks_the_move_comparison() {
    // The rings of the square pocket have straight sides: without its
    // closing move a ring keeps its points, and only the form breaks.
    let old = old_of("square pocket Waterline Inside");
    let (rings, _) = pieces(&old);
    let mut open = old.clone();
    open.moves.remove(rings[0].moves.end - 1);
    let (g, at) = move_gap(&old, &open);
    assert!(g.is_infinite() && at.contains("closed flag"), "{g} at {at}");
}

#[test]
fn a_chorded_arc_breaks_the_move_comparison() {
    let old = old_of("pocket with an island Waterline Inside");
    let (rings, _) = pieces(&old);
    let ring = rings.iter().find(|r| r.arcs > 0).expect("a ring with arcs");
    let mut chords = old.clone();
    for m in &mut chords.moves[ring.moves.clone()] {
        m.arc = None;
    }
    let (g, at) = move_gap(&old, &chords);
    assert!(g.is_infinite() && (at.contains("chords") || at.contains("exact circle")), "{g} at {at}");
}

#[test]
fn the_kernel_square_pocket_cuts_the_moves_of_the_old_planner() {
    let c = cases(holds);
    // Sync 4 (#4881): Outside is refused by the helix rule of a1, by name
    // (`built`); #7494 puts it back (6 cases).
    assert_eq!(c.len(), 4, "Waterline and OffsetRings, each Inside and Auto; Outside is refused by the helix");
    let bad = read(c);
    assert!(bad.is_empty(), "the kernel's moves differ from the old planner's:\n{}", bad.join("\n"));
}

/// #4648, point 1: the kernel cuts as arcs what the old planner fits as
/// arcs (the op's arc fit in `kernel_emit`, `ARC_FIT_TOL`). The island
/// pocket with Auto has the same ring set on the two sides, so each of its
/// old arcs has a partner: before the fit, 6 rings were chords.
#[test]
fn the_kernel_pocket_cuts_the_arcs_of_the_old_planner() {
    let c = cases(|n| n == "pocket with an island Waterline Auto");
    assert_eq!(c.len(), 1);
    for (n, old, new) in c {
        // Sync 4 (#4881): the flat circle of a1 is one more closed run of
        // arcs (kernel 9 rings, old 8): an entry move, read off (`read`).
        let (with_flat, (new, helices)) = (pieces(&new).0.len(), super::k6_pocket::without_flat_circles(&n, &new));
        let (o, k) = (pieces(&old).0, pieces(&new).0);
        assert_eq!(with_flat, k.len() + helices, "{n}: each flat circle of a1 reads as one ring");
        assert_eq!(o.len(), k.len(), "{n}: the same ring count");
        assert!(o.iter().any(|r| r.arcs > 0), "{n}: the old pocket cuts arcs");
        let arcs: Vec<String> =
            breaches(&old, &new).into_iter().filter(|b| b.1.contains("as chords") || b.1.contains("exact circle")).map(|b| b.1).collect();
        assert!(arcs.is_empty(), "{n}: the kernel cuts an old arc as chords:\n{}", arcs.join("\n"));
    }
}

/// The open part of #4648 (each case reads its breaches on stderr): the
/// arcs are fixed, OffsetRings compares by its ring step, and the ring
/// set of a closed pocket with an island is the old one for Inside and
/// Outside (pinned by `ring_set.rs`; their moves differ only by the named
/// link order, `docs/decisions/4648-island-rings.md`, so they are not
/// read here). The island pocket with Auto holds (`island_auto`). Open:
/// round a part, the kernel rings stop at the stock edge, and the old
/// rings run on into the air round the stock as whole rings.
#[test]
#[ignore = "known-fail #4648 | kernel_laws | move_compare::the_kernel_pocket_cuts_the_moves_of_the_old_planner | the kernel's moves differ from the old planner's:"]
fn the_kernel_pocket_cuts_the_moves_of_the_old_planner() {
    let bad = read(cases(|n| !holds(n) && !island_auto(n) && !super::ring_set::rings_of_the_old_set(n)));
    // known-fail-assert
    assert!(bad.is_empty(), "the kernel's moves differ from the old planner's:\n{}", bad.join("\n"));
}
