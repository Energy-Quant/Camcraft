//! #897: a spot drill ahead in the program leaves its point's cone standing, as a twist drill's point
//! does - the rest grid must sweep the cone, not a full disc. Provenance: our own test over cone trigonometry.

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
        cycle: CycleChoice::spot_to(4.0).expect("a mouth"),
        peck: 0.0,
        dwell: 0.0,
        feed: 100.0,
        plunge_feed: 50.0,
        holes: vec![Hole { xy: Point2::new(0.0, 0.0), radius: 3.0, entry_z: 20.0, floor_z: 10.0, through: false, stepped: false }],
        cross: vec![],
        picks: Default::default(),
    }
}

fn ahead_of_second(kind: ToolKind) -> Vec<Ahead> {
    let world = new_world();
    let mut h = History::default();
    let mut tool = catalog().into_iter().find(|(n, _)| *n == "DR-0600").map(|(_, t)| t).expect("catalog drill");
    tool.kind = kind;
    tool.tip_angle = 90.0;
    tool.flute_len = 12.0;
    h.execute(&world, AddTool::new(&world, "T", tool).expect("tool"));
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 60.0, dy: 60.0, dz: 20.0 }, Location::default()).expect("stock"));
    for name in ["S1", "S2"] {
        h.execute(&world, CreateOperation::new(&world, name, "T", SrcRef::Stock, spot_op()).expect("create"));
        h.execute(&world, GenerateOperation::new(&world, name).expect("generate"));
    }
    all_ahead(&world, "S2", false)
}

#[test]
fn a_spot_drill_ahead_sweeps_its_cone_like_a_drill() {
    for kind in [ToolKind::SpotDrill, ToolKind::Drill] {
        let a = ahead_of_second(kind);
        assert_eq!(a.len(), 1, "{kind:?}");
        assert!(a[0].cut, "{kind:?} cut");
        let cone = a[0].cone.unwrap_or_else(|| panic!("{kind:?} reads a cone"));
        assert!((cone - 1.0).abs() < 1e-12, "{kind:?}: cot(45) = 1, got {cone}");
        assert!(a[0].drill, "{kind:?} is a pointed drill");
    }
}
