//! The feed of an Adaptive pocket's Offset-rings fallback (issue #7113).
//! Provenance: radial chip thinning (hex = fz * 2 sqrt(r - r^2), r = ae/D;
//! machining handbooks), read through `camcraft_tools::cutting::thinning_factor`.
//!
//! The feed of an Adaptive op holds chip thinning for its optimal load
//! (`apply_cutting_data` raises fz by 1 / factor). The fallback rings cut
//! up to the full tool width (a narrow channel is almost a slot), so they
//! run at the op feed times the factor - the feed without the thinning -
//! and the note says so. A hand-set feed is only lowered, never raised.

use crate::cl::PathBuilder;

use super::pocket::{PocketParams, PocketStrategy};

/// The cutting feed for passes that `actual` planned in an op of
/// `p.strategy`: `p.feed`, except an Adaptive op whose passes are the
/// Offset rings, which runs without the chip thinning of its load (said
/// once on the path).
pub(super) fn ring_feed(b: &mut PathBuilder, p: &PocketParams, actual: PocketStrategy) -> f64 {
    if p.strategy != PocketStrategy::Adaptive || actual != PocketStrategy::OffsetRings {
        return p.feed;
    }
    let factor = camcraft_tools::cutting::thinning_factor(p.optimal_load);
    if !(factor.is_finite() && factor > 0.0 && factor < 1.0) {
        return p.feed;
    }
    let feed = p.feed * factor;
    b.note_once(&format!(
        "adaptive: the op feed {:.0} mm/min holds chip thinning for an optimal load of {:.0}% of D; \
         the Offset rings cut up to the full tool width, so they run at {feed:.0} mm/min",
        p.feed,
        p.optimal_load * 100.0
    ));
    feed
}
