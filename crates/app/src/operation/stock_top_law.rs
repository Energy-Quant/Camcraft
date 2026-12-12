//! Issue #1091: generate's wiring of `verify::acquit_by_stock_top` - a vertical dive the column law convicted against the stock's highest point is re-read against the stock and part solids under the tool; our own reading of the shop rule "never rapid into uncut stock", no vendor material consulted.

use crate::cl::Toolpath;
use crate::operation::SrcRef;
use crate::geometry::Triangle;
use crate::tools::ToolGeom;
use crate::verify::{self, Mode, VerifyContext, Warning};

use super::material::Z_TOL;

/// Re-read `warns`' dive convictions against the solids that bound what
/// the op can meet, in the path's own frame: `stock`, the stock the
/// column law judged (`material_source::judged_stock`), and `part`, the
/// op's own material. With no judged stock the column law read the op's
/// region in its place - no solid bounds that reading, so every
/// conviction stands. The caller passes no stock either when the stock's
/// chord is unknown (#1091 review, #1056: a from-model copy whose source
/// is gone - `model_fidelity::stock_fidelity_known`). `excess` is the op's model excess (#864/#904):
/// the material may stand that much outside its facets. Only removes
/// convictions (see the sim's module).
pub(super) fn acquit(
    path: &Toolpath,
    mode: Mode,
    stock: Option<&[Triangle]>,
    part: &[Triangle],
    tool: &ToolGeom,
    excess: f64,
    warns: &mut Vec<Warning>,
) {
    let Some(stock) = stock else { return };
    if !warns.iter().any(|w| matches!(w, Warning::RapidInStock { .. })) {
        return;
    }
    verify::acquit_by_stock_top(path, mode, &[stock, part], tool, Z_TOL, excess, warns);
}

/// #5448: law (c4) reads a column no move has cut at the stock's highest
/// point too, so its convictions are re-read the same way
/// (`verify::acquit_kerf_by_stock_top`): against `stock` and `part`
/// under the band, in the frame `cx` was judged in, `bodies` as the
/// verdict read them. With no stock, as for a dive, every conviction
/// stands; the caller passes [`kerf_stock`]. Only removes convictions.
pub(super) fn acquit_kerf(
    path: &Toolpath,
    cx: &VerifyContext,
    bodies: &[std::ops::Range<usize>],
    stock: Option<&[Triangle]>,
    part: &[Triangle],
    warns: &mut Vec<Warning>,
) {
    let Some(stock) = stock else { return };
    if !warns.iter().any(|w| matches!(w, Warning::ShankHit { part: false, .. })) {
        return;
    }
    verify::acquit_kerf_by_stock_top(path, cx, bodies, &[stock, part], Z_TOL, warns);
}

/// #5448: the stock [`acquit_kerf`] reads, in the world frame: the judged
/// stock, else - for a Stock source, whose source IS the stock and has no
/// separate judged one - the source's own facets (`material`), as the tap
/// entry and the band around the parts read it. Under a compound index
/// the verdict caps an uncut column at the corner max of the stock's world
/// box in the plane's frame, far over a turned stock's own top; with no
/// stock to re-read, every pass of a Stock pocket there was a shank hit.
/// A model source with no judged stock keeps none: its region stands in.
pub(super) fn kerf_stock<'a>(judged: Option<&'a [Triangle]>, src: &SrcRef, material: &'a [Triangle]) -> Option<&'a [Triangle]> {
    judged.or_else(|| matches!(src, SrcRef::Stock).then_some(material))
}
