//! The marks the program declares (#1595): the program sim credits an
//! Engrave's or a Trace's cut into the finished part only as the mark
//! its OWN operation carries a law for - its cutter's sweep, no deeper
//! than the operation's mark budget (`operation::mark_law`), and only on
//! the part(s) the operation marks (#1627: its source entities for a
//! part source; every setup part for a stock source, #1607). The budget
//! and target are computed here from the operation as it stands, never
//! read from a cached record, so file data cannot state a deeper mark
//! than the operation does (the #529 bound, by construction). An
//! operation on any other kind declares no mark and is judged against
//! the sharp model - stricter, never looser.
//!
//! The setup law of every declared cut (marks, edge breaks, corner
//! reliefs) is here too (#7130, [`in_frame`] and [`judge`]): a cut is
//! credited only in the block it was made in, and only where its moves
//! are the verdict frame's coordinates.
//!
//! Provenance: our own wiring of this repo's mark law onto the sim
//! crate's `credit_marks`. No vendor material consulted.

use super::Planned;
use super::held::Held;
use crate::stock_sim::{Deviation, Mark, SimOp};

/// Whether the moves of `p` are in the coordinates of `frame`, the setup
/// the verdict is read in: its own setup, or one that holds the part the
/// same way (#7130: a datum copy). A setup that holds the part
/// differently declares nothing here - its moves are not this frame's.
///
/// This says WHERE a cut is, not that the cut is in the stock: the caller
/// passes only the operations that cut the block the verdict reads
/// (`carry::Walked::block_start`). The same hold on a later new block
/// (#320) does not have the earlier cut, so its credit there would
/// forgive a real gouge.
pub(super) fn in_frame(
    world: &flecs_ecs::prelude::World,
    p: &Planned,
    spanned: bool,
    frame: &Option<String>,
) -> bool {
    if !spanned {
        return true;
    }
    let own = crate::setup::effective(world, p.setup.as_deref());
    own == *frame
        || matches!((own.as_deref(), frame.as_deref()), (Some(a), Some(b)) if crate::setup_stock::same_hold(world, a, b))
}

/// The marks the program declares, in the frame the verdict is read in.
/// `cut` is the operations that cut the judged block; [`in_frame`] says
/// which of them declare here.
pub(super) fn program_marks<'a>(
    world: &flecs_ecs::prelude::World,
    cut: &'a [Planned],
    spanned: bool,
    frame: &Option<String>,
) -> Vec<Mark<'a>> {
    cut.iter()
        .filter(|p| in_frame(world, p, spanned, frame))
        .filter_map(|p| {
            let mark = p.mark.as_ref()?;
            Some(Mark {
                op: SimOp { moves: &p.moves, radius: p.radius, ball: p.ball, cone: p.cone, corner: p.corner },
                budget: mark.budget,
                target: mark.target.as_deref(),
            })
        })
        .collect()
}

/// The verdict before leaving `frame`, credited only by the operations in
/// `cut`: those that cut the standing block so far. A later setup's
/// declarations cannot excuse this cut, nor can a block left behind.
pub(super) fn judge(
    world: &flecs_ecs::prelude::World,
    held: &Held,
    frame: &Option<String>,
    cut: &[Planned],
) -> Result<Deviation, String> {
    let facets = crate::setup_align::parts_facets_in(world, frame.as_deref());
    // #864: the same tightened tolerance the final verdict is read at.
    let tol = crate::model_fidelity::program_tol(world)?;
    let breaks = super::breaks::program_breaks(world, cut, true, frame, &facets, tol);
    let marks = program_marks(world, cut, true, frame);
    let reliefs = super::program_corner_reliefs(world, cut, true, frame);
    held.verdict_snapshot(&facets, tol, |dev, tops| {
        super::credit_breaks(dev, tops, &facets, &breaks);
        super::credit_marks(dev, tops, &facets, &marks);
        super::credit_corner_reliefs(dev, tops, &facets, &reliefs);
    })
}
