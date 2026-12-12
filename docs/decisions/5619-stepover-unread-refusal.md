## #5619 - A stated stepover under offset rings or Adaptive is refused by name

**What was decided.** The two MCP operation doors (`add_operation`,
`edit_operation`, and so the script `cam.call`) refuse a call that states a
`stepover` when the resulting strategy spaces its passes by `optimal_load`
(`PocketStrategy::steps_by_load`: Offset rings and Adaptive, so also each 2D
Adaptive and a 3D Pocket with those strategies). The message names the cause
and the fix: set `optimal_load` (stepover / tool diameter, at most 0.5) and
leave `stepover` out (`mcp/stepover_unread.rs`).

**Cause.** The strategy read `optimal_load` and never the stepover, but the
door stored the number and said nothing. A job with `stepover: 4.5` on a D12
posted at 1.76 mm spacing, about five hours instead of 52 minutes, and each
check passed it.

**Why refuse and not convert.** To read `stepover / D` as the load would
change a number that some caller meant as a load. A caller that states both
would have a conflict with no right answer. A refusal asks for the one number
that the strategy reads.

**Why only the stated number.** The stored `stepover` is a required field with
a default (3.0 or the tool row). A refusal on the stored value would refuse
saved files that never stated it, and would refuse the strategy change of
`edit_operation` on an operation that holds the default. The door reads the
call's own patch, flat or inside one kind wrapper. Saved projects, the UI
(which already hides the field, #1512) and the commands are not changed.

**Measured.** `a_stated_stepover_under_a_load_strategy_is_refused_by_name`
fails on the unchanged code (the call is accepted) and passes now, for add of
Offset rings, add of 2D Adaptive and edit of a stored Offset rings pocket. A
call that sets `optimal_load`, or `stepover` with Zigzag, still passes.

**Catalog.** Two shipped scripts stated the dead number
(`multiaxis/indexed`, `2d/adaptive-pocket`). The refusal made their rebuild
fail, so the number is gone from the scripts. The `.camproj` files hold the
default stepover now. The NC files do not change.

**Limits.** An old script that states the number now fails with the message.
A caller that edits `strategy` and `stepover` in two calls is not refused.
The commands (`CreateOperation`) accept the stored number as before.
