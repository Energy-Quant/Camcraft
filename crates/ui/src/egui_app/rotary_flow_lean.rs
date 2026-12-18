//! Rotary Flow's two ways to lean the tool (#7342): the tool lead/lag
//! angles, or the lateral shift (#6037). Both pose the tool off the
//! radial (a lead in the plane the part turns in, a lag out of it), so
//! the page takes a lean or a shift, never both: a stated lean disables the shift row, a stated
//! shift disables the lean rows, and each disabled row says why in one
//! line. A project that states both (an old file, MCP) keeps both rows
//! open so either can be cleared, and generate refuses it by name
//! (`camcraft_app::operation::rotary_flow_lean`). Its own module:
//! `multiaxis_page.rs` is at the 400-line law.
//!
//! Provenance: our own UI over the operation parameter model
//! (the reporter's decision on #7342); no vendor material or text.

use super::fields::*;

/// Which of the two lean controls the page holds off, from the values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LeanLock {
    /// A lead or lag is stated: the lateral shift row is off.
    pub shift_off: bool,
    /// A shift is stated: the lead and lag rows are off.
    pub lean_off: bool,
    /// Both are stated (an old project): both rows stay open, and
    /// generate refuses until one is cleared.
    pub both: bool,
}

/// The lock the page draws for `lead`, `lag` (degrees) and `shift` (mm).
#[must_use]
pub(crate) fn lean_lock(lead: f64, lag: f64, shift: f64) -> LeanLock {
    let lean = lead != 0.0 || lag != 0.0;
    let shifted = shift != 0.0;
    LeanLock { shift_off: lean && !shifted, lean_off: shifted && !lean, both: lean && shifted }
}

/// The reason under the shift row while a lean holds it off.
pub(crate) const SHIFT_OFF: &str = "off while a tool lead or lag angle is set: lean or shift, pick one (set lead and lag to 0 to shift)";
/// The reason under the lead and lag rows while a shift holds them off.
pub(crate) const LEAN_OFF: &str = "off while a lateral shift is set: lean or shift, pick one (set the shift to 0 to lean)";
/// The line under the rows of a project that states both.
pub(crate) const BOTH: &str = "lead/lag and shift both set: generate refuses this - set one of them to 0";

/// The lateral shift row and its reason line.
pub(super) fn shift_row(ui: &mut Ui, u: Unit, shift: &mut f64, lead: f64, lag: f64) {
    let lock = lean_lock(lead, lag, *shift);
    ui.add_enabled_ui(!lock.shift_off, |ui| prop_row(ui, "Lateral shift", |ui| num(ui, u, shift)));
    hint(ui, "the ball stands this far beside the axis along axis x radial (+ is the front, machine -Y, on an A axis about +X); the contact lands on the side of the ball. Needs a stated axis; the heights stay the radial component. Leans the tool about the rotary, so it is the way to lean on a one-rotary (4-axis) machine");
    if lock.shift_off {
        consequence(ui, SHIFT_OFF);
    }
}

/// The tool lead and lag rows, their reason line, and the max tilt.
pub(super) fn lean_rows(ui: &mut Ui, lead: &mut f64, lag: &mut f64, max_tilt: &mut f64, shift: f64) {
    let lock = lean_lock(*lead, *lag, shift);
    ui.add_enabled_ui(!lock.lean_off, |ui| {
        prop_row(ui, "Tool lead angle", |ui| num_unit(ui, lead, "°"));
        hint(ui, "a tool angle, not the lead-in/out arc: lean with the feed, off the radial from the axis - tips the shank away from the wall ahead of the cut. On a one-rotary (4-axis) machine it is a turn about the rotary on a pass round the part; a helical pass leans it off that turn, and the post refuses those moves");
        prop_row(ui, "Tool lag angle", |ui| num_unit(ui, lag, "°"));
        hint(ui, "a tool angle: lean across the feed (side tilt), off the radial - clears the wall the tool has just cut. It tilts toward the rotary axis, so a one-rotary (4-axis) machine cannot reach it: generate refuses it by name there");
    });
    if lock.lean_off {
        consequence(ui, LEAN_OFF);
    }
    if lock.both {
        consequence(ui, BOTH);
    }
    prop_row(ui, "Max tilt", |ui| num_unit(ui, max_tilt, "°"));
    hint(ui, "the cone the spindle may open from the radial; where the stance demands more, the lean folds onto the cone's edge");
}
