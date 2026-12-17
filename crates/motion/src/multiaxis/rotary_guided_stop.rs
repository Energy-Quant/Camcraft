//! Where a pass of Rotary Guided stops (#7176): before a steep step it
//! never comes back from, before the rotation axis at a bare end of the
//! row, and before an end face beside the ball at an end of what it
//! keeps - each a pure read of the row's radii (and, for the flank, of
//! one predicate), and the notes that name the stops.
//!
//! Provenance: elementary ball geometry over the station grid; our own
//! composition. No vendor material consulted.

use std::ops::Range;

use super::rotary_guided_family::Field;
use super::rotary_guided_twist::KIND;

/// Where pass `k` stops before a steep step (#7176): the axial station
/// of the last station it keeps, and the radius change of the step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stop {
    pub k: usize,
    pub v: f64,
    pub h: f64,
    pub why: Why,
}

/// What a pass stops before (#7176).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Why {
    /// A steep step it never comes back from.
    Step,
    /// The rotation axis: past it the ball would cross the axis, and
    /// nothing past that is cut.
    Axis,
    /// An end face beside the ball: past it the part touches the ball
    /// at or above its equator, or falls away past the jump law between
    /// walked stations, with nothing kept beyond.
    Flank,
}

/// The stations pass `k` keeps of a grid row whose radii are `rho`
/// (`None` in air, and where `crossed`: the ball would cross the axis
/// there), and where it stops (#7176). A jump of more than the
/// ball radius `r` between neighbouring solid stations whose low side
/// never comes back to within a ball radius of the step's top is an
/// end face (or a shoulder) the radial ball cannot follow: the pass
/// stops at the last station before it, and the whole low side - the
/// steep span and all past it - is left uncut. A jump the pass comes
/// back from crosses a flight or a flute: it is kept, for `guard_row`
/// to refuse. A crossing with only air and crossings past it, to one
/// end of the row, is that end of the pass: the pass stops at the last
/// station before it. Any other crossing is kept, for the read to
/// refuse. The kept stations are one range of the grid.
pub(super) fn stop_at_steps(
    r: f64,
    grid: &[f64],
    rho: &[Option<f64>],
    crossed: &[bool],
    k: usize,
) -> (Range<usize>, Vec<Stop>) {
    let n = rho.len().min(grid.len()).min(crossed.len());
    let over = |i: usize| crossed[i];
    // A crossing has no centre: it is no step and no height.
    let rho: Vec<Option<f64>> = (0..n).map(|i| if over(i) { None } else { rho[i] }).collect();
    // The highest solid radius at or before, and at or after, each
    // station (a NaN radius reads as no height: it never lowers a side).
    let mut before = vec![f64::NEG_INFINITY; n];
    let mut after = vec![f64::NEG_INFINITY; n];
    let mut m = f64::NEG_INFINITY;
    for i in 0..n {
        m = rho[i].map_or(m, |q| m.max(q));
        before[i] = m;
    }
    m = f64::NEG_INFINITY;
    for i in (0..n).rev() {
        m = rho[i].map_or(m, |q| m.max(q));
        after[i] = m;
    }
    let (mut first, mut last) = (0usize, n);
    let (mut lo, mut hi): (Option<Stop>, Option<Stop>) = (None, None);
    for i in 0..n.saturating_sub(1) {
        let (Some(a), Some(b)) = (rho[i], rho[i + 1]) else { continue };
        let h = (b - a).abs();
        // A NaN height is no step: it is kept, and the guard refuses it.
        if h.is_nan() || h <= r {
            continue;
        }
        let top = a.max(b);
        if b < a && after[i + 1] < top - r && i + 1 < last {
            last = i + 1;
            hi = Some(Stop { k, v: grid[i], h, why: Why::Step });
        } else if a < b && before[i] < top - r && i + 1 > first {
            first = i + 1;
            lo = Some(Stop { k, v: grid[i + 1], h, why: Why::Step });
        }
    }
    // The ends of the row that hold only air and crossings: the first
    // crossing of each such end ends the pass there, when the pass
    // keeps a station before it (a row of crossings stays refused).
    let bare = |i: usize| over(i) || rho[i].is_none();
    let tail = (0..n).rev().take_while(|&i| bare(i)).filter(|&i| over(i)).last();
    if let Some(p) = tail.filter(|&p| p < last)
        && let Some(i) = (first..p).rev().find(|&i| rho[i].is_some())
    {
        last = p;
        hi = Some(Stop { k, v: grid[i], h: 0.0, why: Why::Axis });
    }
    let head = (0..n).take_while(|&i| bare(i)).filter(|&i| over(i)).last();
    if let Some(p) = head.filter(|&p| p + 1 > first)
        && let Some(i) = (p + 1..last).find(|&i| rho[i].is_some())
    {
        first = p + 1;
        lo = Some(Stop { k, v: grid[i], h: 0.0, why: Why::Axis });
    }
    (first..last.max(first), lo.into_iter().chain(hi).collect())
}

/// The stations pass `k` keeps once its ends are read for the flank
/// (#7176): `keep` is what [`stop_at_steps`] kept of a row whose radii
/// are `rho` (`None` in air), `stops` its stops, and `flank(i)` whether
/// station `i` touches the part at or above the ball's equator. The
/// last solid station of `keep` - past it, to that end of the row, at
/// least one station, and only air or ground cut off by a stop - that
/// is on the flank is an end face beside the ball: the pass stops at
/// the solid station before it, and so on while the new end is on the
/// flank too; the same at the first end. A flank station on the row's
/// own end station (the area's end: what lies past it was never read),
/// one with no solid station kept before it, and every flank station
/// inside the kept range stay, for the guard to refuse.
pub(super) fn stop_at_flanks(
    grid: &[f64],
    rho: &[Option<f64>],
    keep: Range<usize>,
    mut stops: Vec<Stop>,
    k: usize,
    mut flank: impl FnMut(usize) -> bool,
) -> (Range<usize>, Vec<Stop>) {
    let n = rho.len().min(grid.len());
    let (mut first, mut last) = (keep.start.min(n), keep.end.min(n));
    let solid = |i: usize| rho[i].is_some();
    let mut hi = None;
    while let Some(i) = (first..last).rev().find(|&i| solid(i))
        && i + 1 < n
        && let Some(j) = (first..i).rev().find(|&j| solid(j))
        && flank(i)
    {
        last = j + 1;
        hi = Some(Stop { k, v: grid[j], h: 0.0, why: Why::Flank });
    }
    let mut lo = None;
    while let Some(i) = (first..last).find(|&i| solid(i))
        && i > 0
        && let Some(j) = (i + 1..last).find(|&j| solid(j))
        && flank(i)
    {
        first = j;
        lo = Some(Stop { k, v: grid[j], h: 0.0, why: Why::Flank });
    }
    // A flank stop replaces the stop it moved back from.
    if let Some(s) = lo {
        stops.retain(|t| t.v >= s.v);
        stops.insert(0, s);
    }
    if let Some(s) = hi {
        stops.retain(|t| t.v <= s.v || t.why == Why::Flank);
        stops.push(s);
    }
    (first..last.max(first), stops)
}

/// The notes of the passes stopped before a steep step or the axis
/// (#7176): how many, where, and each of the first few.
pub(super) fn stop_notes(f: &Field<'_>, stops: &[Stop]) -> Vec<String> {
    const SHOWN: usize = 6;
    let list = |why: Why| -> Option<(usize, f64, f64, String)> {
        let some: Vec<&Stop> = stops.iter().filter(|s| s.why == why).collect();
        let first = some.first()?;
        let (lo, hi) = some.iter().fold((first.v, first.v), |(a, b), s| (a.min(s.v), b.max(s.v)));
        let each: Vec<String> = some
            .iter()
            .take(SHOWN)
            .map(|s| match why {
                Why::Step => format!("pass {} at {:.3} mm ({:.3} mm)", s.k, s.v, s.h),
                Why::Axis | Why::Flank => format!("pass {} at {:.3} mm", s.k, s.v),
            })
            .collect();
        let more = some.len().saturating_sub(SHOWN);
        let more = if more > 0 { format!(", and {more} more") } else { String::new() };
        Some((some.len(), lo, hi, format!("{}{more}", each.join(", "))))
    };
    let mut out = Vec::new();
    if let Some((n, lo, hi, each)) = list(Why::Step) {
        out.push(format!(
            "{KIND}: {n} pass end(s) stop before a steep end face or wall, where the radius changes by \
             more than the {:.3} mm ball radius between neighbouring stations and never comes back - the \
             radial ball cannot follow it, so the steep span and all past it are left uncut; the stops \
             stand at axial stations {lo:.3} to {hi:.3} mm: {each}; finish that face with another \
             operation",
            f.r
        ));
    }
    if let Some((n, lo, hi, each)) = list(Why::Axis) {
        out.push(format!(
            "{KIND}: {n} pass end(s) stop where the end of the part is thinner than the ball - past them \
             the ball would cross the rotation axis, and the end past them is left uncut; the stops \
             stand at axial stations {lo:.3} to {hi:.3} mm: {each}"
        ));
    }
    if let Some((n, lo, hi, each)) = list(Why::Flank) {
        out.push(format!(
            "{KIND}: {n} pass end(s) stop beside an end face - past them the face touches the ball at or \
             above its equator, or falls away more than the {:.3} mm ball radius within half a ball radius \
             of travel, and never comes back; the radial ball cannot follow it, so the end past them is \
             left uncut; the stops stand at axial stations {lo:.3} to {hi:.3} mm: {each}; finish that \
             face with another operation",
            f.r
        ));
    }
    out
}

#[cfg(test)]
#[path = "rotary_guided_stop/rotary_guided_stop_tests.rs"]
mod tests;
