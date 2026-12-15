//! The one wording of the spindle housing gap (#5775, #7025, #7058): why a
//! machine's spindle housing was not judged against the workholding, and
//! the not-judged line built from it. The post gate, verification,
//! `get_fixture_findings`, the NC simulation and the Issues card read
//! these, so the same gap reads one way on every surface.
//! Provenance: our own code; no vendor material consulted.

use flecs_ecs::prelude::World;

use crate::fixture_struck::{housing_of, spindle_turns, HOUSING_NOT_JUDGED};
use crate::machine::Machine;

/// A stated body size the housing law can use: a finite size above zero.
/// Zero or less is no size (#7058): it would judge nothing and read as
/// checked.
#[must_use]
pub fn usable(size: Option<f64>) -> Option<f64> {
    size.filter(|s| s.is_finite() && *s > 0.0)
}

/// Why the machine mounted at `path` has no spindle housing to judge, or
/// `None` when it has one (or carries no milling spindle at all). Names
/// the size the file leaves out, and says "positive" when a stated size is
/// zero or less.
#[must_use]
pub fn reason(path: &str, machine: Option<&Machine>) -> Option<String> {
    if !spindle_turns(machine) || housing_of(machine).is_some() {
        return None;
    }
    let Some(m) = machine else { return Some("no machine is mounted".to_owned()) };
    let (no_d, no_l) = (usable(m.spindle_d).is_none(), usable(m.spindle_len).is_none());
    let missing = match (no_d, no_l) {
        (true, false) => "diameter",
        (false, true) => "length",
        _ => "diameter and length",
    };
    let stated_bad = (no_d && m.spindle_d.is_some()) || (no_l && m.spindle_len.is_some());
    let size = if stated_bad { "positive spindle body" } else { "spindle body" };
    let name = if m.model.is_empty() { path } else { m.model.as_str() };
    Some(format!("machine '{name}' states no {size} {missing}"))
}

/// The not-judged line of a list of `(reason, operations)` gaps, or `None`
/// for no gap. A gap with no operation names (the NC simulation judges a
/// program, not the operations) gives its reason alone.
#[must_use]
pub fn line(gaps: &[(String, Vec<String>)]) -> Option<String> {
    let clauses: Vec<String> = gaps
        .iter()
        .map(|(reason, ops)| if ops.is_empty() { reason.clone() } else { format!("{reason} ({})", ops.join(", ")) })
        .collect();
    (!clauses.is_empty()).then(|| {
        format!("{HOUSING_NOT_JUDGED}: {} - only the tool, shank and holder were checked", clauses.join("; "))
    })
}

/// The NC simulation's line for the program of `setup`, judged against
/// workholding steel (`steel`): the same reason and wording as the
/// operations' line. `given` is a machine the caller passed in place of
/// the setup's own; without it, the setup's mounted machine is read.
#[must_use]
pub fn nc_line(world: &World, setup: Option<&str>, given: Option<&Machine>, steel: bool) -> Option<String> {
    if !steel {
        return None;
    }
    let reason = match given {
        Some(m) => reason("(given)", Some(m)),
        None => {
            let (path, mounted) = crate::machine::of_setup(world, setup);
            reason(&path, mounted.as_ref())
        }
    };
    line(&[(reason?, Vec::new())])
}
