//! What an earlier operation SURELY removed under its tool (#7441): the one place that says which column a
//! later operation may read as empty. Every reader of the program ahead (the R plane law, the rapid law,
//! the pre-drilled entry, the bore check of a tap and a pilot, the rest grid, the stock carried between
//! setups, the turned family's pilots) gets its numbers from here.
//!
//! Provenance: our own design over the tool shapes of machine-tool handbooks; no vendor material consulted.

use std::borrow::Cow;

use crate::cl::Move;
use crate::geometry::Point3;
use crate::operation::OpParams;
use crate::tools::{Tool, ToolKind};

/// The surely removed column: full `radius` from the open side down to `lift` above the tip of each move.
/// The ball, corner, cone and nose of the tool shape the bottom of that column ([`super::ahead::Ahead`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Credit {
    pub(crate) radius: f64,
    /// How far the column's bottom stands above the tool's tip, mm (0 for most tools).
    pub(crate) lift: f64,
    /// The column ends at a flat face, including a face raised above the tip.
    pub(crate) flat_bottom: bool,
}

/// What `tool` surely removed in an operation of `params`; `None` credits nothing, so the material stays
/// standing (the safe side: air at worst, never a gouge). The match is exhaustive on purpose: a new tool
/// kind does not compile until its author decides what it removes.
pub(crate) fn of(tool: &Tool, params: &OpParams) -> Option<Credit> {
    use ToolKind as K;
    let full = Credit { radius: tool.diameter * 0.5, lift: 0.0, flat_bottom: tool.is_flat_drill() };
    match tool.kind {
        // A probe cuts nothing (#108). A torch (#670) and a wire cut a kerf, and a sinker electrode (#541)
        // burns a box, that no disc mask models.
        K::Probe | K::Torch | K::Electrode | K::Wire => None,
        // The head is wider than its neck and cuts under a roof: the column above it still stands. The
        // neck runs in a slot that an earlier operation cut, and that operation has the credit.
        K::TSlot | K::Keyseat | K::Dovetail | K::Lollipop => None,
        // No cycle proves the pilot and cone of a center drill, and no operation cuts with a form mill yet.
        K::CenterDrill | K::FormMill => None,
        // The cutting face stands one pilot length above the tip. The pilot does not cut: it runs in a bore
        // that an earlier operation made (`operation::bore_ahead`), and that bore keeps its own credit.
        K::Counterbore => Some(camcraft_tools::hole_kinds::pilot(tool).map_or(full, |(_, lift)| Credit {
            lift,
            flat_bottom: true,
            ..full
        })),
        // The full diameter starts above the lead chamfer.
        K::Reamer => Some(camcraft_tools::hole_kinds::lead(tool).map_or(full, |(_, lift)| Credit {
            lift,
            flat_bottom: true,
            ..full
        })),
        // The crests of the thread stand: the sure column is the thread's core, as the stock simulation
        // sweeps it (#266, #985).
        K::Tap | K::ThreadMill | K::ThreadMillSingle => {
            crate::operation::thread_op::sim_radius(tool, params).ok().map(|radius| Credit { radius, ..full })
        }
        K::EndMill | K::BallNose | K::BullNose | K::Taper | K::Drill | K::SpotDrill | K::Bore | K::Turning | K::Groove
        | K::Thread | K::Form | K::Waterjet | K::Laser => Some(full),
    }
}

/// `moves` with the tip raised by `lift` along each move's tool axis: the path of the credited column.
pub(super) fn raised(moves: &[Move], lift: f64) -> Cow<'_, [Move]> {
    if lift == 0.0 {
        return Cow::Borrowed(moves);
    }
    let up = |m: &Move| {
        let [ax, ay, az] = m.axis.unwrap_or([0.0, 0.0, 1.0]);
        let at = |p: Point3| Point3::new(p.x + lift * ax, p.y + lift * ay, p.z + lift * az);
        let mut m = *m;
        (m.from, m.to) = (at(m.from), at(m.to));
        m
    };
    Cow::Owned(moves.iter().map(up).collect())
}

#[cfg(test)]
#[path = "credit_tests.rs"]
mod tests;
