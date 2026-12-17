//! #897: the stock simulation's plan reads a spot drill's point as a drill cone (cot of the half angle,
//! the drill flag), the same as a twist drill's, and a center drill is refused by name.
//! Provenance: our own test over cone trigonometry.

use super::*;
use crate::commands::{AddTool, CreateOperation, GenerateOperation, History, SetStock};
use crate::drilling::{CycleChoice, Hole};
use crate::geo2d::Point2;
use crate::operation::{Height, OpParams, SrcRef};
use crate::schema::Location;
use crate::stock::StockShape;
use crate::tools::{ToolKind, catalog};
use crate::world::new_world;

fn spot_op() -> OpParams {
    OpParams::Drill {
        break_through: None,
        break_through_from: Default::default(),
        clearance_z: Height::fixed(35.0),
        retract_z: None,
        top_z: Height::fixed(20.0),
        bottom_z: None,
        cycle: CycleChoice::Spot,
        peck: 0.0,
        dwell: 0.0,
        feed: 100.0,
        plunge_feed: 50.0,
        holes: vec![Hole { xy: Point2::new(0.0, 0.0), radius: 3.0, entry_z: 20.0, floor_z: 10.0, through: false, stepped: false }],
        cross: vec![],
        picks: Default::default(),
    }
}

/// The plan of a generated spot with a tool of `kind`. No cycle cuts with a
/// center drill, so its path is the spot drill's and the tool is put in after;
/// `plan_ops` is then asked past the freshness gate, which refuses that change.
fn planned(kind: ToolKind, angle: f64) -> Result<Vec<Planned>, String> {
    let world = new_world();
    let mut h = History::default();
    let mut tool = catalog().into_iter().find(|(n, _)| *n == "DR-0600").map(|(_, t)| t).expect("catalog drill");
    tool.kind = if kind == ToolKind::CenterDrill { ToolKind::SpotDrill } else { kind };
    tool.tip_angle = angle;
    tool.flute_len = 12.0;
    h.execute(&world, AddTool::new(&world, "T", tool).expect("tool"));
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 60.0, dy: 60.0, dz: 20.0 }, Location::default()).expect("stock"));
    h.execute(&world, CreateOperation::new(&world, "S1", "T", SrcRef::Stock, spot_op()).expect("create"));
    h.execute(&world, GenerateOperation::new(&world, "S1").expect("generate"));
    if kind == ToolKind::CenterDrill {
        let e = crate::model::find_by_name(&world, "T").expect("the tool");
        let stepped = crate::model::tool_of(&world, &e).map(|t| crate::tools::Tool { kind, tip_diameter: 2.0, width: 3.0, ..t }).expect("a tool");
        e.entity_view(&world).set(crate::schema::ToolDef { tool: stepped, number: Some(1) });
        let op = crate::model::find_by_name(&world, "S1").expect("the operation");
        return plan_ops(&world, &[("S1".to_string(), op)]);
    }
    plan_program(&world)
}

#[test]
fn a_center_drill_is_refused_by_name() {
    let why = planned(ToolKind::CenterDrill, 60.0).err().expect("no plan reads a center drill's pilot");
    assert!(why.contains("S1: tool T: a center drill is not cut yet"), "{why}");
}

#[test]
fn a_spot_drill_plans_its_point_cone_as_a_drill() {
    for (kind, angle, cot) in [(ToolKind::SpotDrill, 90.0, 1.0), (ToolKind::SpotDrill, 120.0, 1.0 / 60.0_f64.to_radians().tan()), (ToolKind::Drill, 90.0, 1.0)] {
        let p = planned(kind, angle).unwrap_or_else(|e| panic!("{kind:?}: {e}"));
        assert_eq!(p.len(), 1, "{kind:?}");
        let c = p[0].cone.unwrap_or_else(|| panic!("{kind:?} plans a cone"));
        assert!((c - cot).abs() < 1e-12, "{kind:?} {angle}: cot {c} vs {cot}");
        assert!(p[0].drill, "{kind:?} is a pointed drill");
    }
}
