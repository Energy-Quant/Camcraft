//! A bore that must already be there (#5180, #4990): a tap and a
//! counterbore's pilot cut nothing in the centre of the hole, so each
//! hole they enter is read open down to their lowest point - the raw
//! stock first (a hole the stock already has is open), then, only where
//! it stands in the way, the stock the program ahead leaves (the prior
//! grid #992 reads for a thread mill). The tap's law is [`super::tap_entry`];
//! the pilot's is [`pilot`] here.
//!
//! Provenance: public handbook practice (the tap-drill hole is made
//! first; a counterbore's pilot guides in the drilled hole and does not
//! cut); the prior-grid reading is #992's. Our own code, no vendor
//! material consulted.

use super::drill_prior::{PriorCell, PriorRead};
use super::thread_entry::lowest_in;
use crate::cl::Toolpath;
use crate::drilling::Hole;
use crate::geometry::Triangle;
use crate::machining2d::GenError;

/// Float slack on the grid's stored heights, mm: a column cut exactly to
/// the tool's lowest point is air there.
pub(super) const Z_SLACK: f64 = 1e-6;

/// How far inside the bore's circle the stock's facets are read, mm: a
/// hole modelled in flats stands a sagitta inside its circle.
pub(super) const RIM: f64 = 0.05;

/// Why a hole is not open, when it is not.
pub(super) enum Shut {
    /// Nothing ahead cut, or the program ahead cannot be read; the raw
    /// stock's height inside the bore, if the setup has a stock.
    NothingAhead(Option<f64>),
    /// The prior grid cannot be read at the hole.
    Unreadable,
    /// The stock the program ahead leaves stands at this height.
    Stands(f64),
}

/// Whether the bore of radius `r` about `hole` is air down to `low`: the
/// stock's facets read over `r` less [`RIM`], the grid over `r` less one
/// cell (a drill of exactly that diameter cuts every column whose centre
/// falls inside it; [`PriorRead::material_top`] pads by half a cell's
/// diagonal, still inside the circle). A bore the program ahead cut below
/// the stock's lowest point is open down to any `low` (#7218). An absent
/// stock is never air: only the prior grid can open the hole then.
pub(super) fn open_to(
    hole: &Hole,
    r: f64,
    low: f64,
    stock: Option<&[Triangle]>,
    prior: &mut PriorCell,
    revolved: bool,
) -> Result<(), Shut> {
    let (x, y) = (hole.xy.x, hole.xy.y);
    let open = |top: Option<f64>| top.is_none_or(|t| t <= low + Z_SLACK);
    let raw = stock.map(|s| super::drill_reach::top_over(&[], s, x, y, r - RIM, None));
    if raw.is_some_and(open) {
        return Ok(());
    }
    let Some(dex) = prior.get() else { return Err(Shut::NothingAhead(raw.flatten())) };
    let read = PriorRead { dex, revolved };
    let Some(ahead) = read.material_top(hole.xy, (r - dex.cell.abs()).max(0.0), Z_SLACK) else {
        return Err(Shut::Unreadable);
    };
    let top = match stock {
        Some(s) => super::drill_reach::top_over(&[], s, x, y, r - RIM, Some(ahead)),
        None => Some(ahead),
    };
    // #7218: the program ahead cut every column of the bore below the
    // stock's lowest point - nothing of the stock is left in it, and
    // under the stock is air (as a gap the stock carries is, #5622).
    let through = stock.and_then(lowest).is_some_and(|b| ahead <= b + Z_SLACK);
    if open(top) || through { Ok(()) } else { Err(Shut::Stands(top.unwrap_or(ahead))) }
}

/// The lowest point of the stock's facets (#7218): no stock stands below
/// it. Read over the whole stock, not the bore alone - a stock lower
/// elsewhere only reads lower, never air too soon. `None` for no facet or
/// a non-finite vertex: an unreadable stock has no bottom to run out of.
fn lowest(stock: &[Triangle]) -> Option<f64> {
    let mut lo = f64::INFINITY;
    for p in stock.iter().flat_map(|t| [t.a, t.b, t.c]) {
        if !p.z.is_finite() {
            return None;
        }
        lo = lo.min(p.z);
    }
    lo.is_finite().then_some(lo)
}

/// The bore laws of a hole cycle's tool: a tap's ([`super::tap_entry`],
/// when the path `taps`) and a counterbore's pilot ([`pilot`]).
#[allow(clippy::too_many_arguments)]
pub(super) fn judge(
    holes: &[Hole],
    path: &Toolpath,
    tool: &crate::tools::Tool,
    taps: bool,
    stock: Option<&[Triangle]>,
    prior: &mut PriorCell,
    revolved: bool,
) -> Result<(), GenError> {
    if taps {
        super::tap_entry::judge(holes, path, tool, stock, prior, revolved)?;
    }
    pilot(holes, path, tool, stock, prior, revolved)
}

/// Why a piloted counterbore's pilot would enter solid stock, by name, or
/// `Ok` when each hole the path enters is air inside the pilot's circle
/// down to the tip (#4990). A pilot is not a cutting edge. `stock` is the
/// raw stock's facets (for a stock-source operation, its own material),
/// `prior` the grid the setup's earlier operations leave. Any other tool
/// passes.
fn pilot(
    holes: &[Hole],
    path: &Toolpath,
    tool: &crate::tools::Tool,
    stock: Option<&[Triangle]>,
    prior: &mut PriorCell,
    revolved: bool,
) -> Result<(), GenError> {
    let Some((pr, _)) = camcraft_tools::hole_kinds::pilot(tool) else { return Ok(()) };
    let d = 2.0 * pr;
    for hole in holes {
        let Some(low) = lowest_in(path, hole) else { continue };
        let (x, y) = (hole.xy.x, hole.xy.y);
        let advice = format!(
            "a counterbore's pilot guides in a bore and does not cut - add a drilling operation of at least the \
             {d:.3} mm pilot diameter, as deep as the pilot, before the counterbore"
        );
        let why = match open_to(hole, pr, low, stock, prior, revolved) {
            Ok(()) => continue,
            Err(Shut::NothingAhead(Some(z))) => format!(
                "the stock stands at z {z:.3} inside it, above the pilot's tip at z {low:.3}, and nothing ahead of \
                 the counterbore in this setup's program opens it"
            ),
            Err(Shut::NothingAhead(None)) => {
                "the setup has no stock to read it from, and nothing ahead of the counterbore in this setup's program opens it"
                    .to_owned()
            }
            Err(Shut::Unreadable) => "the stock the program ahead leaves is unreadable there".to_owned(),
            Err(Shut::Stands(z)) => format!(
                "the stock the program ahead leaves stands at z {z:.3} inside it, above the pilot's tip at z {low:.3}"
            ),
        };
        return Err(GenError::invalid_at(
            format!("the hole at ({x:.3}, {y:.3}) has no pilot bore ahead: {why} - {advice}"),
            crate::geometry::Point3::new(x, y, hole.entry_z),
        ));
    }
    Ok(())
}
