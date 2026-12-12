## #6108 - The estimated time of each operation

**What was decided.**

1. **The stale law of the tool list stays.** A stale cached path still counts in its tool's row, the setup total, the setup sheet and the tool-list export, as `tool_list.rs` has always said. The per-operation estimate (`camcraft_app::op_time::estimate`) answers only for a current operation: a cached path, status Ok, and no tool-gate problem. A stale, failed, blocked or never-generated operation shows no time anywhere (no `est_s` key in MCP, nothing on the band or the Browser row, and "stale" or "-" in its Tool list line), never a 0. So while an operation of a tool is stale, the operation lines under that tool do not add up to the tool row.
2. **"The operations sum to the tool row" holds only with the tool-change allowance added.** The allowance (`tool_list::TOOL_CHANGE_S`, 20 s for each load of a tool) belongs to a load, not to an operation, so it stays on the tool row:
   - tool row = sum of its operations + changes x 20 s;
   - setup total = sum of its rows.
   The Tool list shows it as its own "tool change(s)" line under each tool, with the change count and its minutes. That line is there even when every operation of the tool is stale or not generated. The caption names the 20 s.
3. **Placement.**
   - **Browser:** the time ("est 2:06") goes into the row's small suffix text, just before the state column. The state word and its glyph are one fixed column at the row's right edge, and its width law is untouched.
   - **Properties:** the time goes on the status band's word row ("Post refused · est 2:06"), not on the sub line. At 1366 x 768 the longer sub line wrapped into its own scroll area (the app-bar layout test caught it). The word row has room, and the sub line keeps its length.
4. **MCP keys.** Each `get_job` operation row carries `est_s`, `est_cut_s` and `est_rapid_s`, all in seconds. Cut time includes cycle dwells. The keys are absent (not 0) for an operation that is not current.
5. **A memo of the tally (review of #6152).** `op_time::cached` keeps each path's tally under the path's digest (`op_time_memo`: its stored signature, move count and cycle dwells; the signature is the `sig` field that `Toolpath::new` computes once, so a read of the key walks no move), at most 512 paths. The Browser, the band and the Tool list read an estimate each frame, and the moves are walked once for each path, not once for each frame. The memo is keyed on content, so documents and regenerated paths never share a wrong answer.

**Why.** The issue asks for both "a stale operation shows no time" and "the operations sum to the tool row". Under the existing tool-list law the two conflict while an operation is stale. Changing that law would change the setup sheet and the tool-list export, which the issue does not ask for. Spreading the tool-change allowance over operations would make an operation's time depend on its neighbours.

**Dropped.**
- Excluding stale paths from the tool row.
- Charging the allowance to the first operation of each load.
- Putting the Browser time to the right of "current".
- Putting the band time on the sub line.

**Cost to change later.**
- The stale law is one condition in `op_time::estimate` and one in `tool_list::rows`.
- The placements are one line each in `browser_tree.rs` and `op_page/band.rs`.
- The memo is one module (`op_time_memo.rs`) behind `op_time::cached`; no caller knows of it.
