//! #7470: Rotary Flow's radial stepdown, end to end through the
//! document: the edit command, the generate arm, the kernel's guards
//! and verify. Pinned on the rotary suite's turned bar
//! (`common::rotary_bar`):
//! - no stepdown is the program it was, move for move and note for
//!   note, after an edit to a stepdown and back;
//! - the laddered program verifies clean on the bar, each level held
//!   one stepdown inside the one above: verify's laws
//!   (the radial field law carves the stock move by move, so it judges
//!   each level against the stock the levels before it left) find no
//!   rapid in stock, gouge or shank strike, joins included;
//! - in a blank 4 mm proud of the neck, a ball with 2 mm of flute
//!   strikes its shank on a full-depth pass; in 1 mm levels it strikes
//!   it on fewer than half as many moves. It still strikes it: the
//!   fixture's band covers only part of the stock, and at the deeper
//!   levels the shank meets the uncut wall beside the band, as deep as
//!   the full-depth pass does - verify names it and the post stays
//!   blocked;
//! - a stepdown that is not above 0, a max passes below 1, and a max
//!   passes with no stepdown to cap, are refused by name at the command.
//!
//! Gate map (#7470): covers app::operation, app::commands, sim::verify, motion::multiaxis.
//!
//! Provenance: our own fixtures and engines; nothing from vendor binaries.

mod common;

use camcraft_app::commands::{AddTool, CreateOperation, EditOperationParams, GenerateOperation, History, ImportModel, SetStock};
use camcraft_app::geometry::{quat_from_axis_angle, Mesh, Point3};
use camcraft_app::model;
use camcraft_app::operation::{self, OpParams, OpStatus};
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog;
use camcraft_app::verify::Warning;
use common::rotary_bar::{band_picks, laid_at, params, world_for, Kind};
use flecs_ecs::prelude::World;

fn with_stepdown(stepdown: Option<f64>, max: Option<u32>) -> OpParams {
    let mut p = params(Kind::Flow);
    let OpParams::RotaryFlow { stepdown: s, max_passes: m, .. } = &mut p else { unreachable!("Rotary Flow") };
    (*s, *m) = (stepdown, max);
    p
}

fn edit(world: &World, p: OpParams) {
    let mut h = History::default();
    h.execute(world, EditOperationParams::new(world, "OP", p).expect("edit"));
    h.execute(world, GenerateOperation::new(world, "OP").expect("generate"));
}

fn cache(world: &World) -> camcraft_app::schema::Toolpath {
    model::find_by_name(world, "OP").and_then(|e| model::toolpath_of(world, &e)).expect("cached")
}

fn status(world: &World) -> OpStatus {
    operation::status_of(world, &model::find_by_name(world, "OP").expect("op"))
}

/// The laid bar under a short-fluted ball (2 mm of flute, a d6 shank),
/// in a blank of radius 9 from x 2 to 16: 4 mm of stock over the d10
/// neck, deeper than the flutes. The Flow band covers only part of that
/// blank, so an uncut wall stands beside it (the module's last limit).
fn deep_world(p: OpParams) -> World {
    let world = camcraft_app::world::new_world();
    let mut h = History::default();
    let mut tool = catalog().into_iter().find(|(n, _)| *n == "BN-0600").map(|(_, t)| t).expect("catalog ball");
    tool.flute_len = 2.0;
    tool.shank_d = 6.0;
    h.execute(&world, AddTool::new(&world, "BN-0600", tool).expect("tool"));
    let loc = Location { pos: Point3::new(2.0, 0.0, 0.0), rot: quat_from_axis_angle(1, std::f64::consts::FRAC_PI_2) };
    let stock = SetStock::new(&world, StockShape::Cylinder { diameter: 18.0, height: 14.0 }, loc);
    h.execute(&world, stock.expect("deep stock"));
    h.execute(&world, ImportModel::from_mesh("bar", Mesh::from_facets(laid_at(72))));
    let op = CreateOperation::new(&world, "OP", "BN-0600", band_picks(&world), p);
    h.execute(&world, op.expect("create"));
    h.execute(&world, GenerateOperation::new(&world, "OP").expect("generate"));
    world
}

#[test]
fn no_stepdown_is_the_program_it_was() {
    let world = world_for(Kind::Flow);
    let before = cache(&world).path;
    edit(&world, with_stepdown(Some(0.5), None));
    assert_eq!(status(&world), OpStatus::Ok, "the bar roughs in levels");
    let laddered = cache(&world).path;
    assert_ne!(laddered.moves, before.moves, "a stepdown cuts levels");
    assert!(laddered.notes.iter().any(|n| n.contains("radial stepdown 0.500 mm")), "{:?}", laddered.notes);
    edit(&world, with_stepdown(None, None));
    let after = cache(&world).path;
    assert_eq!(after.moves, before.moves, "no stepdown is the program it was, move for move");
    assert_eq!(after.notes, before.notes, "and note for note");
}

/// The count and the deepest shortfall of the shank strikes verify reads.
fn shank_strikes(world: &World) -> (usize, f64) {
    cache(world).warnings.iter().fold((0, 0.0f64), |(n, worst), w| match w {
        Warning::ShankHit { short_mm, .. } => (n + 1, worst.max(*short_mm)),
        _ => (n, worst),
    })
}

#[test]
fn the_laddered_program_verifies_clean_on_the_bar() {
    let world = world_for(Kind::Flow);
    edit(&world, with_stepdown(Some(0.5), None));
    assert_eq!(status(&world), OpStatus::Ok, "the ladder generates fresh");
    let c = cache(&world);
    let blocking: Vec<_> = c.warnings.iter().filter(|w| w.blocks_post()).collect();
    assert!(blocking.is_empty(), "each level verifies against the stock the levels before it left: {blocking:?}");
    // 1.2 mm of stock over the d10 neck: 3 levels, two held at the
    // stock's radius less 0.5 and 1.0, the last one the part.
    assert!(c.path.notes.iter().any(|n| n.contains("3 levels, held outside radii")), "{:?}", c.path.notes);
}

#[test]
fn the_levels_strike_the_shank_less_than_a_full_depth_pass() {
    let (full_n, full_worst) = shank_strikes(&deep_world(with_stepdown(None, None)));
    assert!(full_n > 0, "a full-depth pass in 4 mm of stock strikes the shank above 2 mm of flute");
    let world = deep_world(with_stepdown(Some(1.0), None));
    assert_eq!(status(&world), OpStatus::Ok, "the ladder generates fresh");
    let (n, worst) = shank_strikes(&world);
    assert!(n * 2 < full_n, "levels: {n} strikes, {worst:.3} mm deep; full depth: {full_n}, {full_worst:.3} mm");
    let notes = cache(&world).path.notes;
    assert!(notes.iter().any(|t| t.contains("radial stepdown 1.000 mm") && t.contains("4 levels")), "{notes:?}");
}

#[test]
fn a_stepdown_that_is_no_depth_and_a_zero_cap_are_refused_by_name() {
    let world = world_for(Kind::Flow);
    for (p, why) in [
        (with_stepdown(Some(0.0), None), "stepdown must be greater than 0"),
        (with_stepdown(Some(-1.0), None), "stepdown must be greater than 0"),
        (with_stepdown(Some(1.0), Some(0)), "max_passes must be 1 or more"),
        (with_stepdown(None, Some(3)), "max_passes caps the stepdown's levels"),
    ] {
        let Err(e) = EditOperationParams::new(&world, "OP", p) else { panic!("{why}: must be refused at the command") };
        assert!(e.to_string().contains(why), "{e}");
    }
}
