//! Rotary Flow's radial stepdown (#7470): the flow pattern cut once per
//! level of the ladder (`rotary_ladder`), top level first, each level
//! the finishing plan at the stock to leave held outside its own floor
//! cylinder, each pass cut only on its spans that meet the setup stock.
//! The levels join on the clearance cylinder, raised clear of the stock.
//!
//! The last level is planned first: its ball centres give the lowest
//! part radius the ladder must reach, and so the number of levels.
//!
//! Provenance: radial stepdown roughing of 4-axis rotary work from
//! general machining practice; our own composition over the kernel's
//! own laws. No vendor material consulted.

use std::cell::Cell;

use crate::cl::{MoveKind, Toolpath};
use crate::finishing3d::scallop_stepover;
use crate::geometry::{Point3, Triangle};
use crate::machining2d::{ARC_FIT_TOL, GenError};

use super::axis::Axis;
use super::retip::{along, UP};
use super::rotary_flow::{flow_core, RotaryFlowParams};
use super::rotary_flow_checks::validate_numbers_as;
use super::rotary_flow_emit::Emitter;
use super::rotary_flow_guard::prove_path;
use super::rotary_flow_pass::boxes_of;
use super::rotary_flow_unwrap;
use super::rotary_ladder::{allowances, check_ladder, ladder_note, level_floors, AirSpec, Ladder};
use super::rotary_leave::{check_leave, grown, lay_down, leave_note, named};
use super::tilt::AxisControl;

const KIND: &str = "Rotary Flow";

/// The levels a stepdown cut, before they are joined.
#[derive(Clone, Debug)]
pub struct Levels {
    /// Each level that met stock, top first: the radius it holds the
    /// ball's lowest point outside (`None`: the last level, the
    /// finishing plan) and its program (tips laid down, its own notes).
    pub cut: Vec<(Option<f64>, Toolpath)>,
    /// The ladder's own notes: the levels, the links, the air skipped.
    pub notes: Vec<String>,
    /// The ball-centre radius every level links and joins on.
    pub hop: f64,
}

/// [`super::rotary_flow_leave`] cut in radial levels of `l.stepdown`
/// from the setup `stock`'s outer radius about `ax` down to the stock
/// to leave `s` (#7470), skipping the air the stock never held.
#[allow(clippy::too_many_arguments)] // the kernel's own reads, plus the ladder
pub fn rotary_flow_ladder(
    chains: &[Vec<Point3>],
    facets: &[Triangle],
    stock: Option<&[Triangle]>,
    ax: &Axis,
    p: &RotaryFlowParams<'_>,
    c: &AxisControl,
    s: f64,
    l: &Ladder,
) -> Result<Toolpath, GenError> {
    let r = validate_numbers_as(KIND, p)?;
    let lv = rotary_flow_levels(chains, facets, stock, ax, p, c, s, l)?;
    let mut notes = lv.notes;
    let mut cut = Vec::with_capacity(lv.cut.len());
    let n = lv.cut.len();
    // Every level plans the same pattern: a note the finishing level
    // gives (the band, its passes) is said once, by it; a roughing
    // level adds only what is its own.
    let mut said: std::collections::HashSet<String> =
        lv.cut.last().map(|(_, p)| p.notes.iter().cloned().collect()).unwrap_or_default();
    for (k, (_, path)) in lv.cut.into_iter().enumerate() {
        if k + 1 < n {
            for t in &path.notes {
                if said.insert(t.clone()) {
                    notes.push(format!("level {}: {t}", k + 1));
                }
            }
        } else {
            notes.extend(path.notes.iter().cloned());
        }
        cut.push(path);
    }
    let path = join(ax, p, c, r, lv.hop, cut, notes)?;
    // The whole program, joins included, against the bare part with
    // the real ball: each level is already proved against the part
    // grown by the stock to leave inside the kernel.
    let tol = ARC_FIT_TOL.min(p.tolerance) * 0.25;
    prove_path(KIND, &path, facets, &boxes_of(facets), r, tol)?;
    Ok(path)
}

/// The levels of [`rotary_flow_ladder`], each the finishing plan at the
/// stock to leave held outside its own floor ([`level_floors`]), proved,
/// not yet joined.
#[allow(clippy::too_many_arguments)] // the kernel's own reads, plus the ladder
pub fn rotary_flow_levels(
    chains: &[Vec<Point3>],
    facets: &[Triangle],
    stock: Option<&[Triangle]>,
    ax: &Axis,
    p: &RotaryFlowParams<'_>,
    c: &AxisControl,
    s: f64,
    l: &Ladder,
) -> Result<Levels, GenError> {
    check_leave(KIND, s)?;
    check_ladder(KIND, l)?;
    let r = validate_numbers_as(KIND, p)?;
    let stock = stock.filter(|f| !f.is_empty()).ok_or_else(|| {
        GenError::Invalid(
            "Rotary Flow: a stepdown needs the setup's stock - the ladder starts at the stock's \
             outer radius about the axis; define the stock, or leave the stepdown empty"
                .into(),
        )
    })?;
    let stock_r = stock_radius(ax, stock)?;
    let rho_mesh = rotary_flow_unwrap::mesh_radius(ax, facets);
    // The links ride where the real ball clears the stock, and where
    // the planned ball (grown by the stock to leave) clears the part:
    // never lower than the user's own cylinders. The index chords sag
    // one budget.
    let need = (stock_r + r).max(rho_mesh + r + s) + 2.0 * ARC_FIT_TOL;
    let hop = need.max(p.retract.unwrap_or(p.clearance));
    let skipped = Cell::new(0usize);
    let spec = |floor: Option<f64>, above: Option<f64>| AirSpec { stock_r, r, floor, above, skipped: &skipped };
    let first = level(chains, facets, stock, ax, p, c, s, hop, spec(None, None))?.ok_or_else(|| {
        GenError::Invalid(format!(
            "Rotary Flow: the stock never reaches the band - every pass at the {s:.3} mm stock to \
             leave lies outside the stock's {stock_r:.3} mm radius; there is nothing to cut"
        ))
    })?;
    let depth = stock_r - low_radius(ax, &first, r + s, r);
    let n = allowances(KIND, s, depth, l)?.len();
    let floors = level_floors(stock_r, l, n);
    let mut notes = vec![ladder_note(KIND, l, &floors, stock_r)];
    if hop > p.retract.unwrap_or(p.clearance) || hop > p.clearance {
        notes.push(format!(
            "Rotary Flow: the stepdown links ride the {hop:.3} mm cylinder (ball centre), clear of \
             the stock"
        ));
    }
    let mut cut: Vec<(Option<f64>, Toolpath)> = Vec::with_capacity(n);
    for (k, &floor) in floors.iter().enumerate() {
        skipped.set(0);
        let above = k.checked_sub(1).and_then(|j| floors[j]);
        let name = match floor {
            Some(f) => format!("level {} of {n} (outside {f:.3} mm)", k + 1),
            None => format!("level {n} of {n} (the part at {s:.3} mm)"),
        };
        match level(chains, facets, stock, ax, p, c, s, hop, spec(floor, above))? {
            None => notes.push(format!("Rotary Flow: {name} meets no stock - dropped")),
            Some(mut path) => {
                if floor.is_some() {
                    path.notes.retain(|t| *t != leave_note(KIND, s));
                }
                notes.push(air_note(&name, skipped.get()));
                cut.push((floor, path));
            }
        }
    }
    if cut.last().is_none_or(|(f, _)| f.is_some()) {
        // The finishing level retraced the level above everywhere: its
        // passes are that level's own (a stepdown deeper than the part).
        notes.push("Rotary Flow: the last level is wholly the level above's - nothing left to cut".into());
    }
    Ok(Levels { cut, notes, hop })
}

/// One level: the finishing plan at the stock to leave `s` (#7409's
/// grown ball), its passes held outside the floor `spec` states and cut
/// on their stock spans, its tips laid down. `None`: no span met stock.
#[allow(clippy::too_many_arguments)]
fn level(
    chains: &[Vec<Point3>],
    facets: &[Triangle],
    stock: &[Triangle],
    ax: &Axis,
    p: &RotaryFlowParams<'_>,
    c: &AxisControl,
    s: f64,
    hop: f64,
    spec: AirSpec<'_>,
) -> Result<Option<Toolpath>, GenError> {
    let r = spec.r;
    let tool = grown(p.tool, s);
    let q = RotaryFlowParams {
        tool: if s == 0.0 { p.tool } else { &tool },
        stepover: Some(p.stepover.unwrap_or_else(|| scallop_stepover(r, p.tolerance))),
        clearance: p.clearance.max(hop),
        retract: Some(hop),
        ..*p
    };
    let planned = flow_core(chains, facets, Some(stock), ax, &q, c, Some(spec)).map_err(|e| named(KIND, s, e))?;
    let Some(mut path) = planned else { return Ok(None) };
    if s > 0.0 {
        lay_down(KIND, &mut path, s)?;
        path.notes.push(leave_note(KIND, s));
    }
    Ok(Some(path))
}

/// One level of [`rotary_flow_levels`] with no air skipped: the
/// finishing plan at `s` held outside `floor` (`None`: the plan itself),
/// linked on `hop`, every pass whole. The reference the air skip is
/// read against (#7470): each move a level drops is a move of this one.
#[allow(clippy::too_many_arguments)] // the kernel's own reads, plus the level
pub fn rotary_flow_held_level(
    chains: &[Vec<Point3>],
    facets: &[Triangle],
    stock: &[Triangle],
    ax: &Axis,
    p: &RotaryFlowParams<'_>,
    c: &AxisControl,
    s: f64,
    hop: f64,
    floor: Option<f64>,
) -> Result<Toolpath, GenError> {
    check_leave(KIND, s)?;
    let r = validate_numbers_as(KIND, p)?;
    let skipped = Cell::new(0usize);
    // A stock radius no chord clears: no move is air.
    let spec = AirSpec { stock_r: f64::INFINITY, r, floor, above: None, skipped: &skipped };
    level(chains, facets, stock, ax, p, c, s, hop, spec)?
        .ok_or_else(|| GenError::Empty("Rotary Flow: the held level planned no moves".into()))
}

/// The stock's outer radius about the axis: its farthest vertex.
fn stock_radius(ax: &Axis, stock: &[Triangle]) -> Result<f64, GenError> {
    let all_finite = stock.iter().all(|t| t.a.is_finite() && t.b.is_finite() && t.c.is_finite());
    let rr = rotary_flow_unwrap::mesh_radius(ax, stock);
    if !(all_finite && rr.is_finite() && rr > 0.0) {
        return Err(GenError::Invalid(
            "Rotary Flow: the setup's stock has no finite radius about the axis - the stepdown \
             cannot read the top of its ladder"
                .into(),
        ));
    }
    Ok(rr)
}

/// The lowest part radius under the last level: each cut move's ball
/// centre (the tip lifted `r` along its pose) less `reach`, the ball
/// plus the allowance - a lower bound of the radius it touches.
fn low_radius(ax: &Axis, path: &Toolpath, reach: f64, r: f64) -> f64 {
    path.moves
        .iter()
        .filter(|m| m.kind != MoveKind::Rapid)
        .map(|m| axis_dist(ax, along(m.to, m.axis.unwrap_or(UP), r)) - reach)
        .fold(f64::INFINITY, f64::min)
}

fn axis_dist(ax: &Axis, q: Point3) -> f64 {
    let d = q - ax.origin;
    let v = d.dot(ax.dir);
    let w = d - Point3::new(ax.dir.x * v, ax.dir.y * v, ax.dir.z * v);
    w.dot(w).sqrt()
}

fn air_note(name: &str, skipped: usize) -> String {
    format!("Rotary Flow: {name} skipped {skipped} air moves (outside the stock, or the level above's own)")
}

/// The levels in order, each joined to the next by the kernel's own
/// index on the `hop` cylinder (both ends stand on it, the exit's and
/// the opening's rapids).
fn join(
    ax: &Axis,
    p: &RotaryFlowParams<'_>,
    c: &AxisControl,
    r: f64,
    hop: f64,
    levels: Vec<Toolpath>,
    notes: Vec<String>,
) -> Result<Toolpath, GenError> {
    let mut basis = rotary_flow_unwrap::basis(ax)?;
    basis.shift = p.lateral_shift;
    let mut out: Option<Toolpath> = None;
    for mut next in levels {
        let Some(path) = out.as_mut() else {
            out = Some(next);
            continue;
        };
        let (Some(end), Some(first)) = (path.moves.last().cloned(), next.moves.first().cloned()) else {
            return Err(GenError::Invalid("Rotary Flow: a stepdown level holds no move".into()));
        };
        let centre = |at: Point3, pose: Option<[f64; 3]>| along(at, pose.unwrap_or(UP), r);
        let (from_c, to_c) = (centre(end.to, end.axis), centre(first.to, first.axis));
        let mut emit = Emitter::new(ax, &basis, c, r, hop.max(p.clearance), p.feed, p.plunge_feed);
        emit.open_above(from_c)?;
        emit.index(from_c, to_c, hop.max(p.clearance))?;
        let mut link = emit.finish(Vec::new())?.moves;
        link.remove(0); // the opening's pose record: the tool already stands there
        if let Some(m) = link.first_mut() {
            m.from = end.to;
        }
        if let Some(m) = link.last_mut() {
            m.to = first.from;
        } else if let Some(m) = next.moves.first_mut() {
            m.from = end.to; // no index: the level opens where the last one left
        }
        path.moves.extend(link);
        path.moves.extend(next.moves);
    }
    let mut path = out.ok_or_else(|| GenError::Empty("Rotary Flow: the stepdown cut no level".into()))?;
    path.notes = notes;
    Ok(path)
}
