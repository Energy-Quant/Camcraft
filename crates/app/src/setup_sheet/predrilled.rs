//! Setup-sheet lines for an operation with pre-drilled entry (#1449): the
//! operator is told to drill the entry holes before the operation runs,
//! with each position the current toolpath plunges down, the level it
//! reaches there, and the drilling operation (and its drill's diameter)
//! that made the hole.
//!
//! The sheet decides nothing about a hole. It reads two cached paths and
//! prints where they agree: an entry is a straight feed descent of this
//! operation at the XY of a straight feed descent of a Drill operation
//! ahead of it in the same setup. The proof that the hole is open stays
//! with the generator (`operation::predrilled_entry`); a toolpath that
//! is not current gives no position at all, said by name, never a guess.
//!
//! Provenance: the shop practice of drilling a start hole and plunging
//! the end mill down it (machine-tool handbooks: pocket milling entry
//! methods); the wording and layout are our own. No vendor material
//! consulted.

use flecs_ecs::prelude::{Entity, World};

use super::mm;
use crate::cl::{Move, MoveKind};
use crate::model;
use crate::operation::{self, OpParams, OpStatus, OpType};
use crate::setup;

/// Two XY positions closer than this (mm) are the same hole - the
/// distance the generator's own proof reads two descents as one hole by.
const SAME_HOLE: f64 = 1e-3;

/// One straight descent position: its XY and the lowest Z reached there.
struct Descent {
    x: f64,
    y: f64,
    z: f64,
}

/// A drilled hole ahead: where, how deep it is open at `diameter`, by
/// which operation, with which drill.
struct Drilled {
    x: f64,
    y: f64,
    bottom: f64,
    diameter: f64,
    by: String,
    tool: String,
}

fn same(ax: f64, ay: f64, bx: f64, by: f64) -> bool {
    (ax - bx).hypot(ay - by) <= SAME_HOLE
}

/// The straight feed descents of a path, one per XY, the deepest Z kept.
/// A rapid is not counted: it cuts nothing and enters nothing.
fn descents(moves: &[Move]) -> Vec<Descent> {
    let mut out: Vec<Descent> = Vec::new();
    for m in moves.iter().filter(|m| m.kind != MoveKind::Rapid && m.arc.is_none()) {
        let finite = [m.from.x, m.from.y, m.from.z, m.to.x, m.to.y, m.to.z].iter().all(|v| v.is_finite());
        let vertical = (m.to.x - m.from.x).hypot(m.to.y - m.from.y) <= 1e-9;
        if !(finite && vertical && m.to.z < m.from.z) {
            continue;
        }
        match out.iter_mut().find(|d| same(d.x, d.y, m.to.x, m.to.y)) {
            Some(d) => d.z = d.z.min(m.to.z),
            None => out.push(Descent { x: m.to.x, y: m.to.y, z: m.to.z }),
        }
    }
    out
}

/// Every hole the Drill operations ahead of `name` in the setup `target`
/// made, in program order, each as the column its tool surely removed
/// (`rest::credit`, #7441): a piloted counterbore is open to its face.
fn drilled_ahead(world: &World, name: &str, target: Option<&String>) -> Vec<Drilled> {
    let mut out: Vec<Drilled> = Vec::new();
    for (n, e) in setup::operation_order(world) {
        if n == name {
            break;
        }
        let Some(op) = model::operation_of(world, &e) else {
            continue;
        };
        if op.params.kind() != OpType::Drill || setup::effective(world, op.setup.as_deref()).as_ref() != target {
            continue;
        }
        let Some((diameter, lift)) = model::find_by_name(world, &op.tool)
            .and_then(|t| model::tool_of(world, &t))
            .and_then(|t| crate::rest::credit::of(&t, &op.params))
            .map(|c| (c.radius * 2.0, c.lift))
            .filter(|(d, _)| d.is_finite() && *d > 0.0)
        else {
            continue;
        };
        let Some(path) = model::toolpath_of(world, &e) else {
            continue;
        };
        let by = model::operation_label(world, &n, &e);
        for d in descents(&path.path.moves) {
            out.push(Drilled { x: d.x, y: d.y, bottom: d.z + lift, diameter, by: by.clone(), tool: op.tool.clone() });
        }
    }
    out
}

/// The hole that the entry `d` of a tool of diameter `tool_d` goes down:
/// the widest one there that takes the tool and is open to the entry's
/// depth, else the widest one there (the first of equals).
fn hole_of<'a>(holes: &'a [Drilled], d: &Descent, tool_d: f64) -> Option<&'a Drilled> {
    let widest = |open: bool| {
        holes
            .iter()
            .filter(|h| same(h.x, h.y, d.x, d.y) && (!open || (h.diameter >= tool_d && h.bottom <= d.z + 1e-6)))
            .fold(None::<&Drilled>, |best, h| if best.is_some_and(|b| b.diameter >= h.diameter) { best } else { Some(h) })
    };
    widest(true).or_else(|| widest(false))
}

/// The pre-drilled entry lines under one operation row. Silent unless the
/// operation asks for pre-drilled entry (`links.approach.predrilled`) -
/// the kinds that may ask are gated where the parameter is checked, not
/// here.
pub(super) fn render_predrilled(
    world: &World,
    name: &str,
    entity: &Entity,
    target: Option<&String>,
    params: &OpParams,
    out: &mut String,
) {
    if !params.links().is_some_and(|l| l.approach.predrilled) {
        return;
    }
    let current = (operation::status_of(world, entity) == OpStatus::Ok)
        .then(|| model::toolpath_of(world, entity))
        .flatten();
    let Some(path) = current else {
        out.push_str(
            "      PRE-DRILLED ENTRY: drill the entry holes before this operation runs\n      ! the entry positions are not known - the toolpath is not current; generate the operation\n",
        );
        return;
    };
    let holes = drilled_ahead(world, name, target);
    let tool_d = model::operation_of(world, entity)
        .and_then(|op| model::find_by_name(world, &op.tool))
        .and_then(|t| model::tool_of(world, &t))
        .map_or(0.0, |t| t.diameter);
    let entries: Vec<(Descent, &Drilled)> = descents(&path.path.moves)
        .into_iter()
        .filter_map(|d| hole_of(&holes, &d, tool_d).map(|h| (d, h)))
        .collect();
    if entries.is_empty() {
        out.push_str(
            "      PRE-DRILLED ENTRY: asked, but the toolpath goes down no drilled hole - the entry of the operation stands\n",
        );
        return;
    }
    out.push_str("      PRE-DRILLED ENTRY: drill these holes before this operation runs - the tool plunges down them\n");
    for (i, (d, h)) in entries.iter().enumerate() {
        out.push_str(&format!(
            "      entry {:>2}  X {}  Y {}  to Z {}  hole D {} by {} ({})\n",
            i + 1,
            mm(d.x),
            mm(d.y),
            mm(d.z),
            mm(h.diameter),
            h.by,
            h.tool,
        ));
    }
}
