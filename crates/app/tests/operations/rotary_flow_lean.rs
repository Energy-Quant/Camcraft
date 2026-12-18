//! #7342: Rotary Flow states a lean (tool lead/lag) OR a lateral shift,
//! never both. A project that states both - an old file - is refused at
//! generate by name, never summed. On a machine with one rotary (the
//! microARC 4's A about X) a lag is refused at generate by name, not
//! posted as moves the 4-axis post rejects one by one; a lead on the ring
//! band, and a shift alone, generate there.
//!
//! Part of the `operations` suite. Gate map: covers app::operation (the RotaryFlow arm's lean gate,
//! `rotary_flow_lean`), the project file reader.
//!
//! Provenance: our own fixtures over our own machine files; no vendor
//! material.

use flecs_ecs::prelude::World;

use camcraft_app::commands::{AddTool, CreateOperation, GenerateOperation, History, ImportModel, LoadMachine, SetStock};
use camcraft_app::geometry::{feature, Mesh, Point3, Triangle};
use camcraft_app::model;
use camcraft_app::operation::{FeatureSel, GeoSel, Height, OpParams, OpStatus, SrcRef};
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog;

/// An A about X, stated `[1, 0, 0]`: one rotary.
const MICROARC: &str = "Tormach 770MX + microARC 4";
/// A head A about X and B about Y: two rotaries.
const TRUNNION: &str = "Tilt-head 5-axis";

/// `rotary_flow_band.rs`'s turned bar laid along world X: wall r6 with
/// the shoulder r6 to r5 between x = 2 and x = 8, neck r5; 72 facets
/// around, capped.
fn bar() -> Vec<Triangle> {
    let pt = |rho: f64, s: f64, j: usize| {
        let th = std::f64::consts::TAU * j as f64 / 72.0;
        Point3::new(s, rho * th.cos(), rho * th.sin())
    };
    let meridian = [(0.0, -16.0), (6.0, -16.0), (6.0, -8.0), (6.0, 2.0), (5.0, 8.0), (5.0, 16.0), (0.0, 16.0)];
    let mut f = Vec::new();
    for w in meridian.windows(2) {
        let ((ra, za), (rb, zb)) = (w[0], w[1]);
        for j in 0..72 {
            let k = (j + 1) % 72;
            let (a1, a2, b1, b2) = (pt(ra, za, j), pt(ra, za, k), pt(rb, zb, j), pt(rb, zb, k));
            if ra <= 1e-12 {
                f.push(Triangle::new(a1, b2, b1));
            } else if rb <= 1e-12 {
                f.push(Triangle::new(a1, a2, b2));
            } else {
                f.push(Triangle::new(a1, a2, b2));
                f.push(Triangle::new(a1, b2, b1));
            }
        }
    }
    f
}

fn flow(lead: f64, lag: f64, shift: f64) -> OpParams {
    OpParams::RotaryFlow {
        tolerance: 0.1,
        stepover: Some(2.0),
        clearance_z: Height::fixed(25.0),
        retract_z: None,
        feed: 500.0,
        plunge_feed: 100.0,
        climb: true,
        link_style: camcraft_app::multiaxis::RotaryLinkStyle::Lift,
        lateral_shift: shift,
        stock_to_leave: 0.0,
        lead_deg: lead,
        lag_deg: lag,
        max_tilt_deg: 60.0,
        stated_axis: Some([1.0, 0.0, 0.0]),
        stepdown: None,
        max_passes: None,
    }
}

/// The ring chains at x = 2 and x = 8 (the shoulder): the band's two sides.
fn band_picks(world: &World) -> SrcRef {
    let e = model::find_by_name(world, "bar").expect("bar");
    let f = model::features_of(world, &e).expect("features");
    let mut items: Vec<(f64, GeoSel)> = feature::chains(&f)
        .into_iter()
        .filter_map(|c| {
            let pts = feature::chain_points(&f, &c);
            let at = [2.0, 8.0].into_iter().find(|&st| pts.len() >= 10 && pts.iter().all(|p| (p[0] - st).abs() < 1e-4));
            at.map(|st| (st, GeoSel { entity: "bar".into(), feature: FeatureSel::Chain(c.id) }))
        })
        .collect();
    items.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(items.len(), 2, "the band's two ring chains");
    SrcRef::Selection(items.into_iter().map(|(_, g)| g).collect())
}

fn build(params: OpParams, machine: Option<&str>) -> World {
    let world = camcraft_app::world::new_world();
    let mut h = History::default();
    let tool = catalog().into_iter().find(|(n, _)| *n == "BN-0600").map(|(_, t)| t).expect("catalog ball");
    h.execute(&world, AddTool::new(&world, "BN-0600", tool).expect("tool"));
    if let Some(m) = machine {
        h.execute(&world, LoadMachine::builtin(&world, m).expect("machine"));
    }
    let loc = Location {
        pos: Point3::new(-16.0, 0.0, 0.0),
        rot: camcraft_app::geometry::quat_from_axis_angle(1, std::f64::consts::FRAC_PI_2),
    };
    h.execute(&world, SetStock::new(&world, StockShape::Cylinder { diameter: 12.0, height: 32.0 }, loc).expect("stock"));
    h.execute(&world, ImportModel::from_mesh("bar", Mesh::from_facets(bar())));
    h.execute(&world, CreateOperation::new(&world, "OP", "BN-0600", band_picks(&world), params).expect("create"));
    world
}

/// The generation's refusal text, or "generated" when it ran (and left
/// the op Ok).
fn generate(world: &World) -> String {
    match GenerateOperation::new(world, "OP") {
        Err(e) => e.to_string(),
        Ok(cmd) => {
            History::default().execute(world, cmd);
            let e = model::find_by_name(world, "OP").expect("op");
            match camcraft_app::operation::status_of(world, &e) {
                OpStatus::Ok => "generated".into(),
                other => format!("{other:?}"),
            }
        }
    }
}

#[test]
fn a_project_with_lead_and_shift_both_set_is_refused_by_name() {
    // An old project states both: the file reads (the two stay
    // editable on the page), and generate refuses - on any machine.
    for machine in [None, Some(TRUNNION), Some(MICROARC)] {
        for (lead, lag) in [(10.0, 0.0), (0.0, 5.0)] {
            let world = build(flow(lead, lag, 1.0), machine);
            let got = generate(&world);
            assert!(got.contains("lead/lag and shift both set; pick one"), "{machine:?} lead {lead} lag {lag}: {got}");
        }
    }
}

#[test]
fn a_one_rotary_machine_refuses_a_lag_at_generate_and_takes_a_lead_or_a_shift() {
    for (lead, lag) in [(0.0, 10.0), (2.0, 10.0)] {
        let got = generate(&build(flow(lead, lag, 0.0), Some(MICROARC)));
        assert!(
            got.contains("Tormach 770MX + microARC 4 has one rotary (A)")
                && got.contains("lag angle of 10.000 deg tilts the tool across the feed, toward the rotary axis"),
            "lead {lead} lag {lag}: {got}"
        );
    }
    // The ring band's Lift passes run round the part: a small lead is a
    // turn about A, as on main, and generates (the post writes A only).
    assert_eq!(generate(&build(flow(2.0, 0.0, 0.0), Some(MICROARC))), "generated", "a lead of 2 deg");
    assert_eq!(generate(&build(flow(0.0, 0.0, 1.0), Some(MICROARC))), "generated", "a shift alone");
    assert_eq!(generate(&build(flow(0.0, 0.0, 0.0), Some(MICROARC))), "generated", "no lean");
}

#[test]
fn a_two_rotary_machine_keeps_the_lean() {
    // The gate hands a 5-axis lean to the kernel: whatever the kernel
    // answers, the gate's own refusals do not name it. (On this bar the
    // kernel still refuses even a 3 deg lead at the first cut chord, the
    // pose jump #7342 names; its fix pins "generated" here.)
    let got = generate(&build(flow(3.0, 0.0, 0.0), Some(TRUNNION)));
    assert!(!got.contains("has one rotary") && !got.contains("both set"), "{got}");
    assert_eq!(generate(&build(flow(0.0, 0.0, 1.0), Some(TRUNNION))), "generated", "a shift alone");
}
