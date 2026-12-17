//! A trace through all the stages of the kernel (#4236): the chain region
//! of a trace (#4176) goes through the real guide, order, load, link and
//! entry stages, and the law kit reads L1 to L7 and the link rule on it.
//! The entry of a trace is in air above the material top, a ramp along
//! its own curve or a plunge: the chain region has no area beside the
//! curve, so no lead in the plane is proved.
//!
//! L7 reads a record made by hand from the picked chains (a trace at
//! offset 0 is its chain), not from a kernel run.
//! Provenance: our own design record (RECOMMENDED.md "#4024 - Path kernel
//! K0", "Stage 6: Entry and exit") and
//! docs/decisions/4176-kernel-guides-medial-trace-helix.md decision 4.

use camcraft_pathkernel::entry::{
    ArcChoice, EntryChoice, EntryKind, EntryPlanner, EntryStage, HELIX_NO_ROOM, Heights, Hole, MaterialChoice, NO_SAFE_ENTRY, TRACE_ENTRY_MOVE, TRACE_STRAIGHT_UP,
};
use camcraft_pathkernel::guide::{Curve, Family, GuideChoice, GuidePlanner, TraceOffset, TracePlanner};
use camcraft_pathkernel::link::{Hop, Level, LinkPolicy, LinkStage, NOT_PLANAR_LINK};
use camcraft_pathkernel::load::{LoadControl, LoadStage};
use camcraft_pathkernel::order::{OrderChoice, OrderStage, StartSide};
use camcraft_pathkernel::plan::{Cut, Step};
use camcraft_pathkernel::{
    AxisControl, Chain, KernelRegion, Loop, MaterialSide, PlanePoint, Point2, Recipe, Refusal, Region, Selection, ToolShape, Verdict, WorkPlane, chain_region,
};

use super::guide_kit::{p, rect};
use super::kit::{Case, Law, Outcome, Planners, plan_cuts, run};
use super::registry::{KindRecipe, check_all, law_failures};
use super::standins::ShapeReader;

/// The open chain (0, 0) - (20, 0) - (20, 10).
fn ell() -> Vec<Point2> {
    vec![p(0.0, 0.0), p(20.0, 0.0), p(20.0, 10.0)]
}

/// The closed square of side 10 at (30, 0), counter-clockwise.
fn square() -> Vec<Point2> {
    rect(30.0, 0.0, 40.0, 10.0)
}

fn region_of(chains: Vec<Chain>) -> Result<KernelRegion, Refusal> {
    let tool = ToolShape::disc(1.0, 0.0, true, 10.0)?;
    let sel = Selection::new(chains).map_err(|_| Refusal::new(camcraft_pathkernel::Stage::Region, "the trace fixture failed"))?;
    chain_region(&sel, WorkPlane::setup_xy(0.0)?, tool, Region::empty())
}

fn open_trace(_m: MaterialSide) -> Result<KernelRegion, Refusal> {
    region_of(vec![Chain::open(ell())?])
}

fn closed_trace(_m: MaterialSide) -> Result<KernelRegion, Refusal> {
    region_of(vec![Chain::closed(square())?])
}

/// The open chain and the closed square in one selection: two cuts, so
/// the link stage runs between them.
fn two_traces(_m: MaterialSide) -> Result<KernelRegion, Refusal> {
    region_of(vec![Chain::open(ell())?, Chain::closed(square())?])
}

/// The five stages of the kernel, with the material top 2 mm above the
/// cut and a load limit of the default (ae/D 0.5).
fn planners() -> Result<Planners, Refusal> {
    let entry = EntryStage::new(Heights::new(2.0, 1.0, 10.0)?, ArcChoice::new(2.0, 90.0)?, 0.01)?;
    Ok(Planners {
        guide: Box::new(TracePlanner),
        order: Box::new(OrderStage),
        load: Box::new(LoadStage::default()),
        link: Box::new(LinkStage),
        entry: Box::new(entry),
    })
}

fn recipe(kind: EntryKind) -> Result<Recipe, Refusal> {
    let guide = GuideChoice::Trace(TraceOffset::new(0.0)?);
    let entry = EntryChoice::new(kind, 2.0, vec![])?.with_material(MaterialChoice::new(5.0, Some(1.0))?);
    Recipe::new(WorkPlane::setup_xy(0.0)?, AxisControl::Normal, guide, LoadControl::None, OrderChoice::default(), LinkPolicy::StayWhereProved, entry)
}

/// The record of a trace at offset 0: the chains themselves, at the depth
/// 0, in the order of the selection.
fn record(chains: Vec<(Vec<Point2>, bool)>) -> Result<Vec<Curve>, Refusal> {
    chains
        .into_iter()
        .map(|(pts, closed)| {
            let pts = pts.into_iter().map(|q| PlanePoint::new(q, 0.0)).collect::<Result<Vec<_>, _>>()?;
            Curve::new(pts, None, closed, 0, Family::Trace)
        })
        .collect()
}

fn case(name: &'static str, region: fn(MaterialSide) -> Result<KernelRegion, Refusal>, kind: EntryKind, rec: Vec<Curve>) -> Result<Case, Refusal> {
    let stock = Region::new(vec![Loop::new(rect(-5.0, -5.0, 45.0, 15.0)).map_err(|_| Refusal::new(camcraft_pathkernel::Stage::Region, "the stock fixture failed"))?])
        .map_err(|_| Refusal::new(camcraft_pathkernel::Stage::Region, "the stock fixture failed"))?;
    let reader = Box::new(ShapeReader(stock.clone()));
    Ok(Case { name, region, material: MaterialSide::Inside, recipe: recipe(kind)?, stock, reader, no_split: false, recorded: Some(rec) })
}

/// The trace as one kind: an open chain with a ramp entry, a closed chain
/// with a plunge entry, and the two chains in one selection with each
/// entry kind (two cuts, a link between them).
fn trace_kind() -> Result<KindRecipe, Refusal> {
    let both = || record(vec![(ell(), false), (square(), true)]);
    let cases = vec![
        case("trace, open chain, ramp", open_trace, EntryKind::Ramp, record(vec![(ell(), false)])?)?,
        case("trace, closed chain, plunge", closed_trace, EntryKind::Plunge, record(vec![(square(), true)])?)?,
        case("trace, two chains, ramp", two_traces, EntryKind::Ramp, both()?)?,
        case("trace, two chains, plunge", two_traces, EntryKind::Plunge, both()?)?,
    ];
    Ok(KindRecipe { planners: planners()?, cases, refusals: vec![], refused_sides: vec![] })
}

#[test]
fn a_trace_runs_through_every_stage_and_obeys_every_law() {
    let kr = trace_kind().unwrap();
    let f = law_failures("trace", &kr);
    assert!(f.is_empty(), "{}", f.join("\n"));
    for c in &kr.cases {
        let v = check_all(&kr.planners, c);
        assert_eq!(v.len(), 8, "{}: L1 to L7 and the link rule", c.name);
        assert!(v.iter().all(|x| x.held()), "{}: {v:?}", c.name);
    }
}

#[test]
fn a_trace_enters_by_the_asked_ramp_or_plunge_and_exits_with_no_lead_out() {
    let kr = trace_kind().unwrap();
    let kinds = [EntryKind::Ramp, EntryKind::Plunge, EntryKind::Ramp, EntryKind::Plunge];
    for (c, kind) in kr.cases.iter().zip(kinds) {
        let r = run(&kr.planners, c, StartSide::Auto).unwrap();
        let cuts = r.plan.steps().iter().filter(|s| matches!(s, Step::Cut(_))).count();
        let entries: Vec<_> = r.plan.steps().iter().filter_map(|s| if let Step::Entry(e) = s { Some(e) } else { None }).collect();
        // Each cut of a trace has its own entry: the link between two cuts
        // lifts by name.
        assert_eq!(entries.len(), cuts, "{}: one entry for each cut", c.name);
        assert!(entries.iter().all(|e| e.kind() == kind && e.lead().is_none()), "{}: {entries:?}", c.name);
        assert!(r.entries.iter().all(|v| v.postable()), "{}: {:?}", c.name, r.entries);
        let lifts: Vec<&str> = r.plan.steps().iter().filter_map(|s| if let Step::Link(Hop::Lift(why)) = s { Some(why.get()) } else { None }).collect();
        assert_eq!(lifts, vec![NOT_PLANAR_LINK; cuts - 1], "{}", c.name);
        assert_eq!(r.tally.lifts() as usize, cuts - 1, "{}: the tally counts each lift", c.name);
        let Some(Step::Exit(x)) = r.plan.steps().last() else { panic!("{}: the plan ends with an exit", c.name) };
        assert!(x.lead_out().is_none(), "{}: a trace has no proved room beside its curve", c.name);
        assert_eq!(x.fallback().map(|f| f.reason()), Some(TRACE_STRAIGHT_UP), "{}", c.name);
    }
    // The two-chain cases have two cuts: the real link stage runs.
    assert!(kr.cases.iter().filter(|c| c.name.contains("two chains")).all(|c| plan_cuts(&run(&kr.planners, c, StartSide::Auto).unwrap().plan).len() == 2));
}

/// A straight trace (0, 0) - (20, 0) and a pre-drilled hole at (5, 0) as
/// wide as the tool: the hole and its lead back to the start are in the
/// band of the cut, but a lead in the plane is not a move of a trace.
fn straight_trace() -> (KernelRegion, Cut, EntryStage) {
    let r = region_of(vec![Chain::open(vec![p(0.0, 0.0), p(20.0, 0.0)]).unwrap()]).unwrap();
    let set = TracePlanner.guide(&r, &GuideChoice::Trace(TraceOffset::new(0.0).unwrap()), 1e-3).unwrap();
    let cut = Cut::new(set.out().unwrap().curves()[0].clone(), None).unwrap();
    // A lead-out arc of 1 um fits in the band of 5 um about the cut.
    let stage = EntryStage::new(Heights::new(2.0, 1.0, 10.0).unwrap(), ArcChoice::new(0.001, 90.0).unwrap(), 1e-4).unwrap();
    (r, cut, stage)
}

#[test]
fn a_lead_in_the_band_of_a_trace_is_refused_by_the_trace_rule() {
    let (r, cut, stage) = straight_trace();
    let hole = Hole::new(p(5.0, 0.0), 1.0).unwrap();
    let ramp = MaterialChoice::new(5.0, None).unwrap();
    // Asked a ramp: the hole is tried first, refused by the rule, named,
    // and the ramp along the curve is flown.
    let asked = EntryChoice::new(EntryKind::Ramp, 2.0, vec![hole]).unwrap().with_material(ramp);
    let v = stage.entry(&cut, &r, &Region::empty(), &asked).unwrap();
    let e = v.out().unwrap();
    assert_eq!((e.kind(), e.lead().is_none()), (EntryKind::Ramp, true), "{v:?}");
    let Verdict::Done { notes, .. } = &v else { panic!("a done verdict: {v:?}") };
    assert!(notes.iter().any(|n| n.text().contains("pre-drilled") && n.text().contains(TRACE_ENTRY_MOVE)), "{notes:?}");
    // Asked the hole: it is the only try outside material, so the entry is
    // refused, and the refusal names the trace rule.
    let asked = EntryChoice::new(EntryKind::Predrilled, 2.0, vec![hole]).unwrap();
    let err = stage.entry(&cut, &r, &Region::empty(), &asked).unwrap_err();
    assert_eq!(err.reason(), NO_SAFE_ENTRY);
    assert!(err.tried().contains(&TRACE_ENTRY_MOVE), "{:?}", err.tried());
    // A cleared column at the start of the trace is refused by the rule
    // too: it is not a move of a trace.
    let asked = EntryChoice::new(EntryKind::ClearedColumn, 2.0, vec![]).unwrap();
    let cleared = Region::new(vec![Loop::new(rect(-2.0, -2.0, 2.0, 2.0)).unwrap()]).unwrap();
    let err = stage.entry(&cut, &r, &cleared, &asked).unwrap_err();
    assert!(err.tried().contains(&TRACE_ENTRY_MOVE), "a cleared column at the start of a trace: {:?}", err.tried());
}

#[test]
fn the_exit_of_a_trace_is_a_straight_retract_even_where_an_arc_fits_the_band() {
    let (r, cut, stage) = straight_trace();
    // All round the end of the cut is cleared: an arc of 1 um stays in the
    // cleared material and in the band of the cut.
    let cleared = Region::new(vec![Loop::new(rect(10.0, -10.0, 30.0, 10.0)).unwrap()]).unwrap();
    for x in [stage.exit(&cut, &r, &cleared).unwrap(), stage.exit_in_level(&cut, &r, &cleared, Level::new(&[], &[])).unwrap()] {
        assert!(x.lead_out().is_none(), "{x:?}");
        assert_eq!(x.fallback().map(|f| f.reason()), Some(TRACE_STRAIGHT_UP), "{x:?}");
    }
}

/// Before sync 4 of `side/path-kernel` (#4881) an asked helix on a trace
/// fell back to a named ramp (`an_asked_helix_on_a_trace_falls_back_to_a_named_ramp`).
/// Main's exact helix (a1, #7437) never flies a ramp or a plunge in place
/// of a typed helix: a trace has no area beside its curve, so the helix
/// does not fit, and the entry stage refuses it by name at the start of
/// the trace, on each start side. The laws read that refusal: L1 reads the
/// guide only and holds; L7 is broken (the record has the cut of the
/// trace, the kernel refused it, by name); each other law is refused (not
/// measured) with the reason of the helix.
#[test]
fn an_asked_helix_on_a_trace_is_refused_by_name() {
    let kr = trace_kind().unwrap();
    let mut c = case("trace, open chain, helix", open_trace, EntryKind::Helix, record(vec![(ell(), false)]).unwrap()).unwrap();
    c.recipe = recipe(EntryKind::Helix).unwrap();
    for side in [StartSide::Auto, StartSide::Inside, StartSide::Outside] {
        let Err(e) = run(&kr.planners, &c, side) else { panic!("{side:?}: the helix on a trace is refused") };
        assert_eq!((e.stage(), e.reason(), e.place()), (camcraft_pathkernel::Stage::Entry, HELIX_NO_ROOM, Some(p(0.0, 0.0))), "{side:?}: {e:?}");
    }
    let verdicts = check_all(&kr.planners, &c);
    let laws: Vec<(Law, Outcome)> = verdicts.iter().map(|x| (x.law, x.outcome.clone())).collect();
    let refused = Outcome::Refused(HELIX_NO_ROOM.to_string());
    let want: Vec<(Law, Outcome)> = [Law::L1, Law::L2, Law::L3, Law::L4, Law::L5, Law::L6, Law::L7, Law::Link]
        .into_iter()
        .map(|l| match l {
            Law::L1 => (l, Outcome::Held),
            Law::L7 => (l, Outcome::Broken),
            _ => (l, refused.clone()),
        })
        .collect();
    assert_eq!(laws, want, "the laws on the refused helix of a trace");
    let l7 = &verdicts[6].worst.place;
    assert!(l7.contains("the kernel refused") && l7.contains(HELIX_NO_ROOM), "L7 names the refusal: {l7}");
}
