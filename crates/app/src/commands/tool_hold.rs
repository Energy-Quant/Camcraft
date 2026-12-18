//! #6878: the spindle hold rides the `ChangeTool` edit command. A tool
//! edit that states a speed above the mounted machine's spindle maximum
//! lands at that maximum, and the note says so - so the GUI and the MCP
//! `edit_tool` store the same speed for the same input on the same
//! machine, and a held speed is never silent. #7569: the cap runs before
//! the command is judged, so the gates, the rows in force and the digest
//! all read the speed that lands; and an edit that pushes an operation's
//! chip load over the material's stated upper limit is refused by name.
//! Provenance: our own rule; a machine states its spindle maximum in its
//! machine file, and the chip-load limits are the cutting table's - the
//! same table our own suggestion reads (machine-tool handbooks).

use flecs_ecs::prelude::World;

use super::{ChangeTool, CommandError};
use crate::tools::Tool;

impl ChangeTool {
    /// #6878: hold the stated speed to the mounted machine's spindle
    /// maximum. `ChangeTool::new` calls this before it judges, so every
    /// user edit path stores the held speed, and the whole command - its
    /// gates, its rows and its digest - reads the speed that lands. The
    /// speed stays as stated when no machine or maximum is mounted, the
    /// value is inside the maximum, or the maximum holds no usable
    /// speed; the machine check still holds such a post. Returns the tool
    /// as it lands and, when the cap fired, the hold's note.
    ///
    /// #7569: before the cap lands, every operation on this tool without
    /// its own spindle speed is checked: a chip load over the material's
    /// stated upper limit refuses the edit, and the tool stays as it was
    /// - the post stays refused by the machine check.
    pub(super) fn cap(world: &World, name: &str, next: Tool) -> Result<(Tool, Option<String>), CommandError> {
        let Some(hi) = crate::machine::of(world).1.and_then(|m| m.spindle_max) else {
            return Ok((next, None));
        };
        let rpm = next.rpm;
        if !(rpm.is_finite() && hi.is_finite() && hi > 0.0 && rpm > hi) {
            return Ok((next, None));
        }
        let top = hi.floor();
        // A maximum below 1 rpm holds no usable speed: the tool stays as stated.
        if top <= 0.0 {
            return Ok((next, None));
        }
        if let Some(why) = Self::chip_load_refusal(world, name, &next, top) {
            return Err(why);
        }
        let mut next = next;
        next.rpm = top;
        let note = format!("spindle speed {rpm:.0} rpm held to the machine's maximum {top:.0}");
        Ok((next, Some(note)))
    }

    /// #7569: the first operation whose chip load at the held speed passes
    /// the material's stated upper limit - the fz10 window maximum times
    /// the diameter's chip scale, the table's own reading. An operation
    /// with its own spindle speed states its own pair and is skipped. A
    /// speed the table cannot judge (no stated material, tool material or
    /// flutes, or no readable feed) is skipped: the refusal is for the
    /// pair the edit lands, not for data the tool does not state.
    fn chip_load_refusal(world: &World, name: &str, tool: &Tool, top: f64) -> Option<CommandError> {
        let material = crate::cutting::material_of(world)?;
        let tool_material = tool.tool_material?;
        let flutes = tool.flutes?;
        if flutes == 0 {
            return None;
        }
        // #3068's reading: a V-bit on a router material cuts near its tip.
        let d = if material.router() && tool.kind == crate::tools::ToolKind::Taper {
            0.5 * tool.diameter
        } else {
            tool.diameter
        };
        if !(d.is_finite() && d > 0.0) {
            return None;
        }
        let upper = material.window(tool_material).fz10.1 * material.chip_scale(d);
        let named = crate::model::named_entities(world);
        for (op_name, e) in &named {
            let Some(op) = crate::model::operation_of(world, e) else { continue };
            if op.tool != name || op.spindle_rpm.is_some() {
                continue;
            }
            let Some(feed) = crate::cutting::feed_of(&op.params) else { continue };
            if !(feed.is_finite() && feed > 0.0) {
                continue;
            }
            let fz = feed / (top * f64::from(flutes));
            if fz > upper + 1e-9 {
                return Some(CommandError::Invalid(format!(
                    "tool '{name}': {op_name} runs {feed:.0} at the held {top:.0} rpm. \
                     The chip load is {fz:.4} mm/tooth, over the material's stated {upper:.4}. \
                     State a lower speed, or lower the feed."
                )));
            }
        }
        None
    }

    /// #7569: the final edit lands on the tool as it is. The execution arms
    /// compare before the history entry: a held edit that changes nothing
    /// shows its note without an undo step and clears no redo.
    #[must_use]
    pub fn unchanged(&self) -> bool {
        self.prev == self.next
    }

    /// #6878: the hold line of this edit, for the status line and the MCP
    /// reply, when the speed was held.
    #[must_use]
    pub fn hold_note(&self) -> Option<String> {
        self.hold.clone()
    }
}