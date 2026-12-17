## #6302 - tool library stack, convert preview, holder facts and indexable mill on the kit (slice G4)

**What was decided.** The convert preview and the component stack group use
the kit table (`table_custom`), with the kit tick, kit buttons and the kit
menu for "Add component". The holder facts use `prop_row`. The pickers, the
name, the seat count, the checkbox and the buttons of the "New indexable
mill" modal use the form seam and the kit. Rows, order, values, commands and
accessible names stay. The stack's number fields stay named by their head
and component, through the head label ids. The stack table uses the kit's
compact row density; its Edit and Swap buttons draw short words and keep
the whole accessible name. Each picker of the modal is as wide as its
control column. The seat count keeps the drag step of the plain drag value
it replaces (1 seat for each pixel).

**Why.** Owner rule "conform to SolidCraft in all cases"; the tool list
already uses the kit table.

**Dropped.** The modal frame of the indexable mill stays on `window_chrome`
(its own slice). `tool_cutting_rows.rs` stays a raw grid: it is shared with
the Properties pane. The kit tick has no caption: its AccessKit name is set
by the caller. A kit checkbox with an empty label takes its name from the
column label, which is the same for each row (and empty for the tick
column); a name for each row without a drawn caption does not exist in the
kit (a gap for #6159).

**Cost to change.** Low: each surface is one function.
