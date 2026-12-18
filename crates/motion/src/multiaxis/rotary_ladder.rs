//! The radial stepdown of the rotary ball kinds (#7470): the ladder of
//! levels a roughing run cuts, and the air test that lets a level skip
//! what the setup's stock never held.
//!
//! Level `k` of `n` (0 at the top) is the kind's own finishing plan at
//! its stock to leave `s` (#7409), its ball held outside the cylinder of
//! radius `R - (k + 1) * step` about the axis, `R` the stock's outer
//! radius ([`level_floors`]); the last level is the plan itself. At each
//! station the ball's lowest radius is `max(part + s, floor_k)`, so it
//! stands at most one stepdown below the level above it: no level cuts
//! deeper than the stepdown radially, in a groove the upper levels could
//! not enter as on the open diameter (Rotary Offset's rho law). The
//! guards of every level read the part grown by `s`.
//!
//! The air test reads the setup stock as its enclosing cylinder about
//! the axis (the farthest vertex). The stock left by earlier levels and
//! operations lies inside the blank, so a move whose swept ball misses
//! the cylinder misses every stock the setup can hold there. A level
//! also skips the moves it would only retrace: with no lead and no lag
//! a pose is the station radial of its own centre, so a move whose two
//! centres both stand outside the level above's floor (plus the ball)
//! is that level's own move, the same ball swept the same way - cut
//! there, or skipped there for one of these same two reasons. Neither
//! test skips a move with stock on it. Nothing here reads a kind's own
//! params, so Rotary Guided and Rotary Parallel (#7471, #7472) can use it.
//!
//! Provenance: radial stepdown roughing of 4-axis rotary work from
//! general machining practice; the drift bound is the swept-ball guard's
//! own law (`rotary_flow_guard_sweep::axis_drift`). Our own composition.
//! No vendor material consulted.

use std::cell::Cell;

use crate::geometry::Point3;
use crate::machining2d::GenError;

use super::axis::Axis;
use super::rotary_flow_frame::station_radial;
use super::rotary_flow_unwrap::Basis;
use super::tilt::AxisControl;

/// The most levels one ladder may plan (Rotary Offset's pass budget).
pub const MAX_LEVELS: usize = 200;

/// The stepdown of a rotary ball kind: the radial depth of each level,
/// and an optional cap on the number of levels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ladder {
    /// Radial depth of cut, mm (above 0).
    pub stepdown: f64,
    /// The most levels the ladder may cut; `None` sets no cap.
    pub max_passes: Option<u32>,
}

/// The refusal of an unusable stepdown or cap, in the words of `kind`.
pub fn check_ladder(kind: &str, l: &Ladder) -> Result<(), GenError> {
    if !(l.stepdown.is_finite() && l.stepdown > 0.0) {
        return Err(GenError::Invalid(format!(
            "{kind}: the stepdown must be a radial depth above 0 mm, not {} - leave it empty for \
             one pass at full depth",
            l.stepdown
        )));
    }
    if l.max_passes == Some(0) {
        return Err(GenError::Invalid(format!(
            "{kind}: max passes must be 1 or more - leave it empty for no cap"
        )));
    }
    Ok(())
}

/// The allowances of the ladder, top level first, the last one `s`:
/// enough levels that the top one stands within one stepdown of
/// `depth` (the stock's thickness over the lowest part radius).
pub fn allowances(kind: &str, s: f64, depth: f64, l: &Ladder) -> Result<Vec<f64>, GenError> {
    check_ladder(kind, l)?;
    if !depth.is_finite() {
        return Err(GenError::Invalid(format!("{kind}: the stock's depth over the part is not finite")));
    }
    let over = (depth - s) / l.stepdown;
    // A whole-number depth must not round up into an extra air level.
    let n = if over > 1e-9 { (over - 1e-9).ceil() } else { 1.0 };
    if !(n.is_finite() && n <= MAX_LEVELS as f64) {
        return Err(GenError::Invalid(format!(
            "{kind}: {depth:.3} mm of stock at a {:.3} mm stepdown needs more than {MAX_LEVELS} \
             levels - raise the stepdown",
            l.stepdown
        )));
    }
    let n = (n as usize).max(1);
    if let Some(cap) = l.max_passes.filter(|&m| (m as usize) < n) {
        return Err(GenError::Invalid(format!(
            "{kind}: {depth:.3} mm of stock at a {:.3} mm stepdown needs {n} levels, but max \
             passes is {cap} - raise max passes or the stepdown",
            l.stepdown
        )));
    }
    Ok((0..n).map(|k| s + (n - 1 - k) as f64 * l.stepdown).collect())
}

/// The radius each of `n` levels holds the ball's lowest point outside,
/// top first: one stepdown per level inside the stock's outer radius
/// `stock_r`. The last level holds nothing: it is the finishing plan.
#[must_use]
pub fn level_floors(stock_r: f64, l: &Ladder, n: usize) -> Vec<Option<f64>> {
    (0..n).map(|k| (k + 1 < n).then(|| stock_r - (k + 1) as f64 * l.stepdown)).collect()
}

/// What a level's air test reads: the setup stock's enclosing radius
/// about the axis, the REAL ball's radius, the radius the level holds
/// the ball's lowest point outside ([`level_floors`]), the floor of the
/// level above it (`None` on the top level), and where the count of the
/// air moves it skipped goes.
#[derive(Clone, Copy)]
pub(super) struct AirSpec<'a> {
    pub stock_r: f64,
    pub r: f64,
    pub floor: Option<f64>,
    pub above: Option<f64>,
    pub skipped: &'a Cell<usize>,
}

/// The air test of one level: the setup stock read as its enclosing
/// cylinder of radius `stock_r` about the axis, the real ball `r`.
pub(super) struct Air<'a> {
    ax: &'a Axis,
    basis: &'a Basis,
    stock_r: f64,
    r: f64,
    /// The most a pose leans off its station radial, radians: the lean
    /// law turns the radial by the lead, then by the lag.
    lean: f64,
    floor: Option<f64>,
    /// The ball-centre radius outside which the level above swept the
    /// same moves: only with no lead and no lag (a pose then reads its
    /// own centre alone).
    retrace: Option<f64>,
    skipped: &'a Cell<usize>,
}

impl<'a> Air<'a> {
    pub(super) fn new(ax: &'a Axis, basis: &'a Basis, spec: AirSpec<'a>, c: &AxisControl) -> Self {
        let lean = (c.lead_deg.abs() + c.lag_deg.abs()).to_radians();
        let still = c.lead_deg == 0.0 && c.lag_deg == 0.0;
        let retrace = spec.above.filter(|a| still && a.is_finite()).map(|a| a + spec.r);
        Air { ax, basis, stock_r: spec.stock_r, r: spec.r, lean, floor: spec.floor, retrace, skipped: spec.skipped }
    }

    /// The pass's ball centres held outside the level's floor: a centre
    /// nearer the axis than `floor + r` moves out along the line from the
    /// axis through it (its azimuth about the axis and its place along
    /// the axis unchanged; under a lateral shift its station, read from
    /// the shifted frame, turns slightly). With no floor, the centres as
    /// they are.
    pub(super) fn hold(&self, centers: &[Point3]) -> Vec<Point3> {
        let Some(floor) = self.floor else { return centers.to_vec() };
        let need = floor + self.r;
        centers
            .iter()
            .map(|&q| {
                let w = self.perp(q);
                let foot = q - w;
                let rho = w.dot(w).sqrt();
                if !(rho < need && rho > 1e-9 && need.is_finite()) {
                    return q; // outside already, or on the axis (stock to the air test)
                }
                let k = need / rho;
                Point3::new(foot.x + w.x * k, foot.y + w.y * k, foot.z + w.z * k)
            })
            .collect()
    }

    /// Whether the move between the centres `a` and `b` cuts nothing:
    /// [`outside`](Self::outside) the stock, or a retrace of the level
    /// above (both centres outside its floor plus the ball).
    pub(super) fn is_air(&self, a: Point3, b: Point3) -> bool {
        let rho = |q: Point3| {
            let w = self.perp(q);
            w.dot(w).sqrt()
        };
        self.outside(a, b) || self.retrace.is_some_and(|need| rho(a) >= need && rho(b) >= need)
    }

    /// The component of `p - origin` across the axis.
    fn perp(&self, p: Point3) -> Point3 {
        let d = p - self.ax.origin;
        let v = d.dot(self.ax.dir);
        d - Point3::new(self.ax.dir.x * v, self.ax.dir.y * v, self.ax.dir.z * v)
    }

    /// Whether the real ball, swept on the move between the centres `a`
    /// and `b`, stays outside the stock's cylinder. The chord's nearest
    /// approach to the axis is exact; the controller's interpolated
    /// ball leaves the chord by at most `r (1 - cos(theta / 2))`, theta
    /// the turn of the pose (station radials plus the lean at both
    /// ends). Anything not finite, or on the axis, is stock.
    pub(super) fn outside(&self, a: Point3, b: Point3) -> bool {
        let (Some(na), Some(nb)) = (station_radial(self.ax, self.basis, a), station_radial(self.ax, self.basis, b)) else {
            return false;
        };
        let dot = (na[0] * nb[0] + na[1] * nb[1] + na[2] * nb[2]).clamp(-1.0, 1.0);
        let turn = (crate::det_trig::acos(dot) + 2.0 * self.lean).min(std::f64::consts::PI);
        let drift = self.r * (1.0 - crate::det_trig::sin_cos(0.5 * turn).1);
        let near = self.chord_to_axis(a, b);
        let clear = near - self.r - drift;
        clear.is_finite() && self.stock_r.is_finite() && clear > self.stock_r
    }

    /// The least distance from the chord `a..b` to the axis line.
    fn chord_to_axis(&self, a: Point3, b: Point3) -> f64 {
        let (wa, wb) = (self.perp(a), self.perp(b));
        let d = wb - wa;
        let dd = d.dot(d);
        let t = if dd > 1e-30 { (-wa.dot(d) / dd).clamp(0.0, 1.0) } else { 0.0 };
        let w = Point3::new(wa.x + d.x * t, wa.y + d.y * t, wa.z + d.z * t);
        w.dot(w).sqrt()
    }

    /// The spans of one pass that meet stock: the runs of moves that
    /// are not air, each with its two end stations. An all-air pass has
    /// none. The air moves dropped are counted.
    pub(super) fn spans<'c>(&self, centers: &'c [Point3]) -> Vec<&'c [Point3]> {
        let mut out = Vec::new();
        let mut from: Option<usize> = None;
        for (i, w) in centers.windows(2).enumerate() {
            if self.is_air(w[0], w[1]) {
                self.skipped.set(self.skipped.get() + 1);
                if let Some(s) = from.take() {
                    out.push(&centers[s..=i]);
                }
            } else if from.is_none() {
                from = Some(i);
            }
        }
        if let Some(s) = from {
            out.push(&centers[s..]);
        }
        out
    }
}

/// The ladder's note: the level count, the stepdown and the floors.
#[must_use]
pub fn ladder_note(kind: &str, l: &Ladder, floors: &[Option<f64>], stock_r: f64) -> String {
    let list: Vec<String> = floors.iter().flatten().map(|f| format!("{f:.3}")).collect();
    let held = if list.is_empty() { String::new() } else { format!(", held outside radii {} mm", list.join(", ")) };
    format!(
        "{kind}: radial stepdown {:.3} mm from the stock's {stock_r:.3} mm radius - {} levels{held}, \
         the last one the part at its stock to leave",
        l.stepdown,
        floors.len(),
    )
}

#[cfg(test)]
#[path = "rotary_ladder_tests.rs"]
mod tests;
