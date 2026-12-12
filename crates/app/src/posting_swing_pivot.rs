//! Where the swing clauses measure from (#5455): the point a setup's
//! work-turning rotary pivots about. The index-swing clause
//! (`posting_index_swing.rs`) and its standing sibling
//! (`posting_swing_standing.rs`) read the swept radius of the work, and
//! the tool tip's height, about the rotary's line. A setup whose WCS
//! origin is not on that line (a first side with its work zero on the
//! stock top) states how far the origin is from the pivot, and both
//! clauses measure from `origin - wcs_from_pivot`.
//!
//! Provenance: our own design (issue #5455). The geometry is plain rigid
//! body motion: a turn keeps every point's distance from its own line,
//! and two turns keep the distance from the point where their lines
//! meet - so the radius must be taken from that line or point, never
//! from another one. No vendor implementation inspected.
//!
//! The laws:
//! - **Stated.** `SetupDef::wcs_from_pivot` is the WCS origin less a
//!   point of the rotary line (for two rotaries that turn the work, the
//!   point where their lines meet), mm along the document axes - the
//!   axes the WCS origin itself is stored in. `[0, 0, 0]` states that
//!   the origin is on the pivot.
//! - **Not stated.** The clauses read the WCS origin as the pivot, as
//!   they did before #5455, and the gate report names the setup on its
//!   not-judged line ([`PIVOT_NOT_STATED`]): the reading can be too high
//!   or too low, and the user sees that nobody stated it.
//! - **Garbled.** A figure that is not finite never reaches a setup (the
//!   command and the loader refuse it, [`invalid`]); one written past
//!   them makes every swept distance non-finite, which the clauses
//!   refuse.

use super::index_swing::{Verdict, verdict};
use crate::{model, setup};
use flecs_ecs::prelude::World;

/// The prefix of the not-stated line, said once.
pub const PIVOT_NOT_STATED: &str = "rotary pivot not stated";

/// The setup's stated WCS origin from its rotary pivot (`None`: not
/// stated).
#[must_use]
pub fn stated(world: &World, declared: Option<&str>) -> Option<[f64; 3]> {
    setup::effective(world, declared).and_then(|name| setup::def_of(world, &name)).and_then(|d| d.wcs_from_pivot)
}

/// Why a stated figure is no offset, or `None`.
#[must_use]
pub fn invalid(v: Option<[f64; 3]>) -> Option<String> {
    v.and_then(|v| crate::post::trunnion_mount::invalid("WCS origin from the rotary pivot", v))
}

/// The point the swing clauses measure from, and whether a setup stated
/// it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct About {
    /// The pivot in document coordinates: the WCS origin less the stated
    /// figure, or the WCS origin itself.
    pub point: [f64; 3],
    pub stated: bool,
}

impl About {
    /// What the sweep of two turning rotaries is measured from, for a
    /// message.
    pub(super) fn word(&self) -> &'static str {
        if self.stated { "the stated rotary pivot" } else { "the WCS origin" }
    }

    /// The index-swing refusal's note on a `stacked` sweep (else empty).
    pub(super) fn whence(&self, stacked: bool) -> String {
        if stacked { format!(" (from {}: more than one rotary turns the work)", self.word()) } else { String::new() }
    }
}

/// The pivot of the setup `declared` resolves to.
pub(super) fn about(world: &World, declared: Option<&str>) -> About {
    let (_, origin) = super::wcs_context(world, declared);
    match stated(world, declared) {
        Some(v) => About { point: [origin[0] - v[0], origin[1] - v[1], origin[2] - v[2]], stated: true },
        None => About { point: origin, stated: false },
    }
}

/// The not-stated line: every setup whose ops the index-swing clause
/// judges while it states no `wcs_from_pivot`, in program order, once.
pub(super) fn not_stated(world: &World) -> Option<String> {
    let ops = super::program_ops(world).ok()?;
    let mut names: Vec<String> = Vec::new();
    for (_, e) in ops {
        let Some(op) = model::operation_of(world, &e) else { continue };
        let Some(m) = crate::machine::of_setup(world, op.setup.as_deref()).1 else { continue };
        if !matches!(verdict(&m), Some(Verdict::Judged { .. })) || stated(world, op.setup.as_deref()).is_some() {
            continue;
        }
        let name = setup::effective(world, op.setup.as_deref()).unwrap_or_else(|| "the document's setup".to_owned());
        if !names.contains(&name) {
            names.push(name);
        }
    }
    (!names.is_empty()).then(|| {
        format!(
            "{PIVOT_NOT_STATED}: {} - the turn of the work under the tool is judged as if the WCS origin sits on \
             the rotary's line (state the setup's wcs_from_pivot)",
            names.join(", ")
        )
    })
}
