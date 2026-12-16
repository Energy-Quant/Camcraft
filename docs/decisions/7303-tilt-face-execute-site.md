## #7303 - Red main: the tilt-from-face MCP tool shares the pick tools' history call

**Decided:** `set_tilt_from_face` (#6973, `crates/app/src/mcp/tilt_face_tools.rs`)
stores its new parameters through `hole_pick_tools::store_params`, the one
`EditOperationParams` + `history.execute(` of the hole pick tools. The count
`history_execute_sites` falls from 296 to 295 on main 037ac66eb, the
baseline. The baseline is not changed.

**Why:** #7258 tightened the baseline to 295 while #6973 was open; #6973
passed alone against the older main and added one site. A shared helper
removes the new site without a raise of the limit and without a change to a
process file. The command and its undo step are the same as before.

**Dropped:** raising the baseline (the issue forbids it); routing the other
identical sites (`hole_groups.rs`, `thread_infeed_tools.rs`) through the
helper too: that drops the count under the baseline, and a lower baseline is
a change to `xtask/boundary-baseline.txt`, a process file, outside a red-main
fix.

**Cost to change later:** none. A later PR can move more sites to the
helper and lower the baseline with `cargo xtask boundary --lower`.
