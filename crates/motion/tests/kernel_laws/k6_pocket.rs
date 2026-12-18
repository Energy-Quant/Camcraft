//! #3752 (K6 of the path kernel): the 2D Pocket recipe on the kernel
//! (`machining2d::pocket_on_kernel`), with the pins of the issue:
//! - Inside, Outside and Auto (Waterline) cut the same rings on a pocket
//!   without an island (with an island, each start side cuts the old
//!   planner's rings, #4648: `ring_set.rs`);
//! - the rings of a square pocket do not lift, and each lift on a pocket
//!   with an island and round a part has a named reason;
//! - no ramp entry ends in a dead end: each ramp descends along its own
//!   first cut and ends at its start;
//! - the verifier finds no rapid in stock, no plunge into stock, no gouge;
//! - a closed pocket with no pre-drilled hole and no helix or ramp is
//!   refused by name;
//! - the old planner against the kernel with the law measures (#4154).

use super::common::law_measure::{EntryKind as MeasuredEntry, EntryStart, Readings, measure};
use super::fixture::{R, STEP, TOP, band, parts, planned_deg, pocket_params, region, side, spec_round, stock};
use camcraft_motion::cl::{MoveKind, Toolpath};
use camcraft_motion::entry::Entry3D;
use camcraft_motion::geo2d::{Point2, Region};
use camcraft_motion::machining2d::{
    CornerRelief, KERNEL_POCKET_NOTE, KERNEL_POCKET_ZIGZAG, KERNEL_RETRACT_AT_CLEARANCE, PassStart, PocketParams, PocketStrategy, StartSide, pocket_kernel_plans, pocket_on_kernel,
    pocket_started_on,
};
use camcraft_motion::pathkernel::entry::{EntryKind, HELIX_NO_ROOM, NO_SAFE_ENTRY};
use camcraft_motion::pathkernel::guide::Curve;
use camcraft_motion::pathkernel::plan::{Plan, Step};
use camcraft_motion::verify::{Mode, ToolGeom, VerifyContext, Warning, verify};

const SIDES: [(&str, PassStart); 3] = [("Auto", PassStart::Auto), ("Inside", PassStart::Inside), ("Outside", PassStart::Outside)];

fn circle(cx: f64, cy: f64, r: f64, n: u32) -> Vec<Point2> {
    (0..n)
        .map(|k| {
            let a = f64::from(k) * std::f64::consts::TAU / f64::from(n);
            Point2::new(cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

fn square(s: f64) -> Vec<Point2> {
    let h = 0.5 * s;
    vec![Point2::new(-h, -h), Point2::new(h, -h), Point2::new(h, h), Point2::new(-h, h)]
}

/// A closed 40 mm square pocket.
pub(super) fn square_pocket() -> Region {
    region(vec![square(40.0)])
}

/// The same pocket with a round island of radius 6 in its middle.
pub(super) fn island_pocket() -> Region {
    let mut hole = circle(0.0, 0.0, 6.0, 96);
    hole.reverse();
    region(vec![square(40.0), hole])
}

/// A closed pocket: no stock is known round it (the walls are the part).
pub(super) fn closed(start: PassStart) -> StartSide {
    StartSide { start, stock: None, around_part: false }
}

fn waterline() -> PocketParams {
    pocket_params(PocketStrategy::Waterline)
}

/// Sync 4 of `side/path-kernel` (#4881): main's exact helix (a1, #7437)
/// never makes a typed helix smaller and never flies a ramp in its place.
/// On a closed pocket of these laws the Outside start begins at the outer
/// ring, where the helix of `pocket_params` does not fit in the
/// cutter-centre area, and the 2D Pocket kind has no seed pick yet that
/// moves the start to where it fits (#7494). Each such case is refused by
/// name; #7494 puts its cut back. True for the start sides of a closed
/// pocket that are refused.
pub(super) fn closed_helix_refused(start: PassStart) -> bool {
    start == PassStart::Outside
}

/// The case `name` is refused by the a1 rule of the entry stage
/// (`HELIX_NO_ROOM`). A case that plans breaks the pin: #7494 puts its
/// cut back and takes it off the list.
pub(super) fn refused_by_the_helix<T, E: std::fmt::Display>(name: &str, r: Result<T, E>) {
    match r {
        Ok(_) => panic!("{name}: the kernel plans a case that sync 4 lists as refused by the helix: put its cut back (#7494)"),
        Err(e) => {
            let t = e.to_string();
            assert!(t.contains("2D Pocket on the path kernel: Entry: ") && t.contains(HELIX_NO_ROOM), "{name}: refused by the helix rule (a1): {t}");
        }
    }
}

/// The indices of the moves of the flat circles of `path`
/// (`law_measure::flat_circle::flat_circles`).
pub(super) fn flat_circle_moves(path: &Toolpath) -> Vec<usize> {
    super::common::law_measure::flat_circle::flat_circles(path).into_iter().flatten().collect()
}

/// `path` without the flat circles of a1 (each closes on its start point,
/// so the moves round it stay a chain), and the count of helices; panics
/// when a helix has no flat circle.
pub(super) fn without_flat_circles(name: &str, path: &Toolpath) -> (Toolpath, usize) {
    let circles = super::common::law_measure::flat_circle::flat_circles(path);
    assert!(circles.iter().all(|r| !r.is_empty()), "{name}: each helix of a1 ends in its flat circle: {circles:?}");
    let drop: Vec<usize> = circles.iter().cloned().flatten().collect();
    let mut out = path.clone();
    out.moves = path.moves.iter().enumerate().filter(|(i, _)| !drop.contains(i)).map(|(_, m)| *m).collect();
    (out, circles.len())
}

/// The cut curves of the plans, in order.
fn cuts(plans: &[&Plan]) -> Vec<Curve> {
    plans
        .iter()
        .flat_map(|p| p.steps().iter())
        .filter_map(|s| if let Step::Cut(c) = s { Some(c.curve().clone()) } else { None })
        .collect()
}

/// The plans of a kernel pocket, its notes, its lift count and the lifts by reason.
type Planned = (Vec<Plan>, Vec<String>, u32, Vec<(&'static str, u32)>);

fn plans_of(area: &Region, p: &PocketParams, s: &StartSide) -> Planned {
    let k = pocket_kernel_plans(area, p, &[], s).unwrap_or_else(|e| panic!("the kernel plans the pocket: {e}"));
    let lifts = k.levels.iter().map(|(l, _, _)| l.tally.lifts()).sum();
    let mut why: Vec<(&'static str, u32)> = Vec::new();
    for (l, _, _) in &k.levels {
        for (r, n) in l.tally.by_reason() {
            why.push((r, *n));
        }
    }
    (k.levels.iter().map(|(l, _, _)| l.plan.clone()).collect(), k.notes, lifts, why)
}

/// True when the two multisets of curves are the same cuts: each curve of
/// `a` has its own partner in `b` that is the same ring, restarted or
/// reversed (`Curve::same_cut`, 1 um).
fn same_rings(a: &[Curve], b: &[Curve]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut used = vec![false; b.len()];
    a.iter().all(|ca| match b.iter().enumerate().find(|(j, cb)| !used[*j] && ca.same_cut(cb)) {
        Some((j, _)) => {
            used[j] = true;
            true
        }
        None => false,
    })
}

#[test]
fn pocket_inside_and_outside_cut_the_same_rings() {
    // #4648: on a pocket with an island, Inside and Outside cut the rings
    // of the distance from the island or from the outer wall (the old
    // planner's set, `ring_set.rs`); Auto keeps the rings of all walls.
    // Sync 4 (#4881): Outside is refused by the helix rule of a1 on both
    // pockets, by name (`closed_helix_refused`, #7494 puts it back).
    let (plans, _, _, _) = plans_of(&island_pocket(), &waterline(), &closed(PassStart::Auto));
    let auto = cuts(&plans.iter().collect::<Vec<_>>());
    for s in [PassStart::Inside, PassStart::Outside] {
        if closed_helix_refused(s) {
            refused_by_the_helix(&format!("pocket with an island {s:?}"), pocket_kernel_plans(&island_pocket(), &waterline(), &[], &closed(s)));
            continue;
        }
        let (plans, _, _, _) = plans_of(&island_pocket(), &waterline(), &closed(s));
        assert!(!same_rings(&auto, &cuts(&plans.iter().collect::<Vec<_>>())), "pocket with an island: {s:?} cuts the rings of Auto");
    }
    let mut sets = Vec::new();
    for (sname, start) in SIDES {
        if closed_helix_refused(start) {
            refused_by_the_helix(&format!("square pocket {sname}"), pocket_kernel_plans(&square_pocket(), &waterline(), &[], &closed(start)));
            continue;
        }
        let (plans, _, _, _) = plans_of(&square_pocket(), &waterline(), &closed(start));
        let c = cuts(&plans.iter().collect::<Vec<_>>());
        eprintln!("square pocket {sname}: {} rings", c.len());
        sets.push((sname, c));
    }
    let (_, auto) = &sets[0];
    assert!(!auto.is_empty(), "square pocket: the kernel cuts rings");
    for (sname, c) in &sets[1..] {
        assert!(same_rings(auto, c), "square pocket: {sname} cuts other rings than Auto");
    }
}

#[test]
fn pocket_rings_do_not_lift() {
    let (_, _, lifts, why) = plans_of(&square_pocket(), &waterline(), &closed(PassStart::Auto));
    assert_eq!(lifts, 0, "the square pocket links each ring at depth: {why:?}");
    for (name, area, s) in [
        ("pocket with an island", island_pocket(), closed(PassStart::Auto)),
        ("pocket with an island, Outside", island_pocket(), closed(PassStart::Outside)),
    ] {
        // Sync 4 (#4881): the Outside start is refused by the helix rule of
        // a1, by name; #7494 puts its lifts back under this pin.
        if closed_helix_refused(s.start) {
            refused_by_the_helix(name, pocket_kernel_plans(&area, &waterline(), &[], &s));
            continue;
        }
        let (_, _, lifts, why) = plans_of(&area, &waterline(), &s);
        let named: u32 = why.iter().map(|(_, n)| n).sum();
        eprintln!("{name}: {lifts} lift(s) {why:?}");
        assert_eq!(named, lifts, "{name}: each lift has a named reason");
        assert!(why.iter().all(|(r, _)| !r.trim().is_empty()), "{name}: each reason is named");
    }
}

#[test]
fn pocket_has_no_dead_end_ramp() {
    let mut p = waterline();
    p.entry = Entry3D::Ramp;
    let mut ramps = 0;
    for (name, area) in [("square pocket", square_pocket()), ("pocket with an island", island_pocket())] {
        for (_, start) in SIDES {
            let (plans, _, _, _) = plans_of(&area, &p, &closed(start));
            for plan in &plans {
                let steps = plan.steps();
                for (i, s) in steps.iter().enumerate() {
                    let Step::Entry(e) = s else { continue };
                    if e.kind() != EntryKind::Ramp {
                        continue;
                    }
                    ramps += 1;
                    let Some(Step::Cut(c)) = steps.get(i + 1) else { panic!("{name}: a ramp entry is not followed by its cut") };
                    let mut line: Vec<Point2> = c.curve().pts().iter().map(|q| q.at()).collect();
                    if c.curve().closed() {
                        line.push(line[0]);
                    }
                    let on = |q: Point2| line.windows(2).any(|w| seg(q, w[0], w[1]) <= 1e-3);
                    assert!(e.descent().iter().all(|q| on(q.at())), "{name}: the ramp leaves its first cut (a dead end)");
                    let end = e.descent().last().map(|q| q.at()).expect("descent");
                    assert!(seg(end, line[0], line[0]) <= 1e-6, "{name}: the ramp ends at the start of its cut");
                }
            }
        }
    }
    assert!(ramps > 0, "the closed pockets enter by the ramp that the user selected");
}

fn seg(p: Point2, a: Point2, b: Point2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    (p.x - (a.x + t * dx)).hypot(p.y - (a.y + t * dy))
}

#[test]
fn a_closed_pocket_without_a_safe_entry_is_refused_by_name() {
    let mut p = waterline();
    p.entry = Entry3D::Plunge;
    let e = pocket_on_kernel(&square_pocket(), &p, &[], &closed(PassStart::Auto)).expect_err("refused, never a plunge into solid");
    assert!(e.to_string().contains(NO_SAFE_ENTRY), "{e}");
    assert!(e.to_string().contains("pre-drill a hole"), "the refusal says how to fix it: {e}");
}

#[test]
fn the_zigzag_pocket_is_refused_by_name_on_the_kernel() {
    for strategy in [PocketStrategy::Zigzag, PocketStrategy::Auto] {
        let e = pocket_on_kernel(&square_pocket(), &pocket_params(strategy), &[], &closed(PassStart::Auto)).expect_err("refused by name");
        assert!(e.to_string().contains(KERNEL_POCKET_ZIGZAG), "{strategy:?}: {e}");
    }
}

/// The verifier on a kernel pocket: no rapid in stock or in the part, no
/// plunge into stock, no gouge; each finding is printed, not silenced.
fn verified(name: &str, path: &Toolpath, area: &Region, st: &Region) {
    let tool = ToolGeom { radius: R, nose_radius: 0.0, flute_len: 30.0, shank_radius: R, shank_len: 10.0, holder_radius: 15.0, holder_len: 30.0 };
    let cx = VerifyContext {
        region: area,
        stock: Some(st),
        tool: &tool,
        mode: Mode::Area,
        stock_top_z: TOP,
        clearance_z: 10.0,
        gouge_tol: 0.01,
        z_tol: 0.05,
        ..VerifyContext::default()
    };
    let warns = verify(path, &cx);
    eprintln!("{name}: {} moves, verifier {warns:?}", path.moves.len());
    let bad: Vec<&Warning> = warns
        .iter()
        .filter(|w| matches!(w, Warning::RapidInStock { .. } | Warning::RapidInPart { .. } | Warning::PlungeIntoStock { .. } | Warning::Gouge { .. }))
        .collect();
    assert!(bad.is_empty(), "{name}: the verifier finds {bad:?}");
}

/// The move pairs of the verifier's `Crossing` findings on `path`.
fn crossings(path: &Toolpath, area: &Region, st: &Region) -> Vec<[usize; 2]> {
    let tool = ToolGeom { radius: R, nose_radius: 0.0, flute_len: 30.0, shank_radius: R, shank_len: 10.0, holder_radius: 15.0, holder_len: 30.0 };
    let cx = VerifyContext { region: area, stock: Some(st), tool: &tool, mode: Mode::Area, stock_top_z: TOP, clearance_z: 10.0, gouge_tol: 0.01, z_tol: 0.05, ..VerifyContext::default() };
    verify(path, &cx).iter().filter_map(|w| if let Warning::Crossing { moves } = w { Some(*moves) } else { None }).collect()
}

/// Sync 4 of `side/path-kernel` (#4881): the verifier's `Crossing` count on
/// each closed kernel pocket that plans. The old planner reads 0 on each.
/// Before the merge the kernel read 0 too. Main's exact helix (a1, #7437)
/// cuts a full flat circle of the helix radius on the floor after each
/// helix, and the rings cut later run through that circle: each crossing
/// is one move of a flat circle against a later cut (`flat_circle_moves`).
/// The post of a kernel path stays held (experimental, and the verifier
/// blocks a `Crossing`); #7494 (the a2 seed pick) reads these again.
const KERNEL_CROSSINGS: [(&str, usize); 8] = [
    ("square pocket Waterline Auto", 1),
    ("square pocket Waterline Inside", 1),
    ("square pocket OffsetRings Auto", 1),
    ("square pocket OffsetRings Inside", 1),
    ("pocket with an island Waterline Auto", 0),
    ("pocket with an island Waterline Inside", 2),
    ("pocket with an island OffsetRings Auto", 29),
    ("pocket with an island OffsetRings Inside", 4),
];

#[test]
fn the_verifier_passes_each_kernel_pocket() {
    let strategies = [PocketStrategy::Waterline, PocketStrategy::OffsetRings];
    for (name, area) in [("square pocket", square_pocket()), ("pocket with an island", island_pocket())] {
        for strategy in strategies {
            for (sname, start) in SIDES {
                let case = format!("{name} {strategy:?} {sname}");
                if closed_helix_refused(start) {
                    refused_by_the_helix(&case, pocket_on_kernel(&area, &pocket_params(strategy), &[], &closed(start)));
                    continue;
                }
                let path = pocket_on_kernel(&area, &pocket_params(strategy), &[], &closed(start)).unwrap_or_else(|e| panic!("{case}: {e}"));
                assert!(path.notes.iter().any(|n| n == KERNEL_POCKET_NOTE), "the status line names the kernel");
                let st = region(vec![square(40.0)]);
                verified(&case, &path, &area, &st);
                let old = pocket_started_on(&area, &pocket_params(strategy), &[], &CornerRelief::default(), &closed(start));
                if let Ok(old) = old {
                    let (o, k) = (crossings(&old, &area, &st), crossings(&path, &area, &st));
                    eprintln!("  crossings: old {} kernel {}", o.len(), k.len());
                    let pinned = KERNEL_CROSSINGS.iter().find(|(n, _)| *n == case).map(|(_, c)| *c);
                    assert_eq!(Some(k.len()), pinned, "{case}: the crossings of the kernel (sync 4, a1 flat circle)");
                    if k.len() > o.len() {
                        let flat = flat_circle_moves(&path);
                        let off: Vec<_> = k.iter().filter(|p| !p.iter().any(|i| flat.contains(i))).collect();
                        assert!(!flat.is_empty() && off.is_empty(), "{case}: each crossing over the old planner's is a move of a1's flat circle: {off:?}");
                    }
                }
            }
        }
    }
    for (pname, part) in parts() {
        for (sname, start) in SIDES {
            let path = pocket_on_kernel(&band(&part), &waterline(), &[], &side(start)).expect("planned");
            let area = stock().offset(4.0 * R).unwrap().difference(&part).unwrap();
            verified(&format!("{pname} {sname}"), &path, &area, &stock());
            // Sync 4 (#4881): Inside reads 2 crossings round each part, each
            // a move of a1's flat circle against a later cut (#7494).
            let k = crossings(&path, &area, &stock());
            let flat = flat_circle_moves(&path);
            assert_eq!(k.len(), if start == PassStart::Inside { 2 } else { 0 }, "{pname} {sname}: the crossings of the kernel");
            assert!(k.iter().all(|p| p.iter().any(|i| flat.contains(i))), "{pname} {sname}: each crossing is a move of a1's flat circle: {k:?}");
        }
    }
}

/// #4407: the converter refuses an exit under the clearance height and
/// never raises it. A retract height under the clearance height is not
/// planned: each exit goes up to the clearance height, and the notes name
/// it. With no retract height (or one at the clearance height) no note.
#[test]
fn a_retract_height_under_the_clearance_is_named_not_raised_in_silence() {
    let area = square_pocket();
    let low = pocket_on_kernel(&area, &pocket_params(PocketStrategy::Waterline), &[], &closed(PassStart::Auto)).expect("planned");
    assert!(low.notes.iter().any(|n| n == KERNEL_RETRACT_AT_CLEARANCE), "{:?}", low.notes);
    let ups: Vec<_> = low.moves.windows(2).filter(|w| w[1].kind == MoveKind::Rapid && w[1].to.z > w[0].to.z).map(|w| w[1].to.z).collect();
    assert!(!ups.is_empty() && ups.iter().all(|&z| z >= 10.0 - 1e-9), "each up rapid ends at the clearance height: {ups:?}");
    let p = PocketParams { retract_z: None, ..pocket_params(PocketStrategy::Waterline) };
    let none = pocket_on_kernel(&area, &p, &[], &closed(PassStart::Auto)).expect("planned");
    assert!(!none.notes.iter().any(|n| n == KERNEL_RETRACT_AT_CLEARANCE), "{:?}", none.notes);
}

/// The law readings of the kernel's 2D Pocket (Waterline) round the disc
/// and the dog bone, the cases of `laws_pockets::pocket_2d_readings_of_the_old_planner`
/// (old: lifts 18 / 26, none named, 18 / 26 entries into solid). Each
/// reading is pinned as measured; the open items are named in the PR and
/// in `docs/decisions/3752-kernel-pocket-recipe.md`. Since #4407 each exit
/// fallback (a straight retract for a lead-out) and the retract at the
/// clearance height are named notes, so L4 holds (`fallback` counts them).
/// Since #4300 each entry plans in its level: Inside reads no crossing
/// (was 1 on each part), and Outside comes down in the swath of the rings
/// cut before (col 2) where it ramped into solid (disc ramp 4, over 362,
/// full 172; dog bone ramp 8). Since #4619 the law kit reads the kernel's
/// helix (straight chords on one circle) as a helix, not as a ramp; and a
/// ring with a full-width stretch may start at a second-choice vertex when
/// only that start stays down: Outside lifts 4 (was 5) on the disc and 8
/// (was 9) on the dog bone. The walk after such a start cuts more at full
/// width (disc full 204, was 173; dog bone full 361, was 103, leave 10,
/// was 2): see `docs/decisions/4619-inside-lifts.md`. Since #4652 the
/// start side keeps the old planner's meaning round a part: the rings are
/// the distance from the part walls only (`RingRef::Part`), Inside cuts
/// them from the part out and Outside from the stock edge in
/// (`docs/decisions/4652-start-side-order.md`). No lift is left (disc 4 / 4
/// and dog bone 10 / 8 before), full width falls to 0 (dog bone Outside 1;
/// was 0 / 204 / 0 / 361). The rings round the part cut at the load of
/// their stepover where the old rings of all walls cut less: over 3507 /
/// 422 / 2587 / 748 (was 1205 / 391 / 812 / 707; Waterline has no load
/// control). The link law now holds on Inside (breaks L6 only, was
/// link L6). Since #4648 the rings are cut as arcs where the old planner
/// fits them; the over count is one for each move over the limit, so one
/// arc in place of its chords counts once: over 1510 / 199 / 190 / 82 (was
/// 3507 / 422 / 2587 / 748; the worst angle of the dog bone Inside is read
/// on the arc, 170, was 173 on its chords). A cut whose
/// arc a link runs along keeps its chords (cross 0).
///
/// Sync 4 of `side/path-kernel` (#4881), read on the merge against the side
/// at d06faa0f0: on Inside (each part) main's exact helix (a1, #7437)
/// enters at another place and cuts a flat circle on the floor after the
/// helix, at full width (full 2, worst 180; 28 chords, 16 over). The ring
/// that runs through that circle keeps its chords: the arc crossing law
/// (`arc_cross`) refuses each fitted arc that crosses another feed, and its
/// arcs cross the flat circle (disc 513 chords, 378 over, where the side
/// cut 2 arcs and 5 lines; dog bone 837 chords, 568 over). Over 1510 to 1993
/// on the disc and 190 to 904 on the dog bone. The link from that ring to
/// the next would cross the flat circle: a named lift (lifts 1), and the
/// next ring enters down its cleared column (col 1). The verifier reads 2
/// crossings, each of the flat circle with a later cut, so the link law
/// breaks too (`link L6`, was `L6`). Outside is as on the side. #7494 (the
/// a2 seed pick of the 2D Pocket kind) reads these again.
#[test]
fn pocket_2d_readings_of_the_kernel() {
    const TABLE: &[super::fixture::Row] = &[
        ("disc Inside",
         "lifts 1 named 1 re 1 | cross 2 leave 0 | entry air 0 hole 0 col 1 solid 1 (plunge 0 ramp 0 helix 1 rapid 0) | over 1993 worst 180 full 2 | fallback 2",
         "link L6"),
        ("disc Outside",
         "lifts 0 named 0 re 0 | cross 0 leave 5 | entry air 1 hole 0 col 0 solid 0 (plunge 0 ramp 0 helix 0 rapid 0) | over 199 worst 145 full 0 | fallback 2",
         "link L6"),
        ("dog bone Inside",
         "lifts 1 named 1 re 1 | cross 2 leave 0 | entry air 0 hole 0 col 1 solid 1 (plunge 0 ramp 0 helix 1 rapid 0) | over 904 worst 180 full 2 | fallback 2",
         "link L6"),
        ("dog bone Outside",
         "lifts 0 named 0 re 0 | cross 0 leave 4 | entry air 1 hole 0 col 0 solid 0 (plunge 0 ramp 0 helix 0 rapid 0) | over 82 worst 180 full 1 | fallback 2",
         "link L6"),
    ];
    let mut cases = Vec::new();
    for (pname, part) in parts() {
        for (sname, start) in [("Inside", PassStart::Inside), ("Outside", PassStart::Outside)] {
            let path = pocket_on_kernel(&band(&part), &waterline(), &[], &side(start)).expect("planned");
            cases.push((format!("{pname} {sname}"), path, spec_round(&part, planned_deg(STEP, R))));
        }
    }
    for (n, path, spec) in &cases {
        let r: Readings = measure(path, spec).unwrap();
        eprintln!("{n}: {} | breaks {}", r.row(), r.breaks(false));
        assert_eq!(r.named_lifts, r.lifts.count, "{n}: each lift is named");
        for e in &r.entries {
            let proved = e.start != EntryStart::Solid || matches!(e.kind, MeasuredEntry::Helix | MeasuredEntry::Ramp);
            assert!(proved, "{n}: a plunge into solid without a proved entry: {e:?}");
        }
    }
    super::fixture::pin("2D Pocket (kernel)", false, TABLE, cases);
}
