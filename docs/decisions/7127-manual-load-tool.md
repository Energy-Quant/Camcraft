## #7127 - A tool loaded by hand (manual load), never through the changer

**What was decided.**

1. **Where the mark lives.** It is a field on the tool, `manual_load` (a
   bool, false when not stated). It goes through `ChangeTool`, the MCP
   `add_tool` definition and the `edit_tool` patch, and the project file
   `ToolDto`, where it is written only when true. The UI tool editor
   carries it through, so an edit in the editor keeps it. The editor has
   no checkbox for it yet.
2. **Project file.** A file that holds a manual-load tool takes a new
   conditional step, v102 (`MANUAL_LOAD_PROJECT_VERSION`), above #5172's
   v101. An older build ignores unknown keys. Without the step it would
   drop the mark and post `T99 M6` for a wired probe again. With the step
   it refuses the file. Files without the mark keep the version they had.
3. **Stream and engine.** The stream carries `PARAM ToolManualLoad 1`
   right before the `TOOL` record of a manual-load tool, and only then, so
   every other stream is byte-identical. The engine takes the mark off at
   that `TOOL` record, so it does not leak into a later tool, and passes it
   as a third argument: `onToolChange(number, name, manual)`. The generic
   ATC macros (`toolChangeMacros`, #2407) are not written around a
   manual-load change, because they belong to the changer.
4. **Which posts write the stops.** A script states that it writes the
   stops with `manualLoadTools = true`. Tormach PathPilot does. Each other
   script refuses a manual-load tool by name, as a warning that blocks the
   write (the `continuousThreading` / `millSpindleReverse` pattern). Such
   a script never writes a `Tn M6` for the tool.
5. **The Tormach stops.**
   - Load stop: before the first operation of the tool, `G53 G0 Z0`,
     `G30` (the operator's tool-change spot), `M5`,
     `(MSG, LOAD Tn <name> BY HAND - NO TOOL CHANGE)` and `M0`. Then the
     usual `G43 Hn` and Z lift follow.
   - Later operations of the same tool get no new stop, also after an
     after-operation `M0`/`M1` or a probe-result check. That repeated
     stop was the #7127 report (14 `T99 M6` for 14 probe operations).
   - Unload stop: after the last operation of the tool, `G53 G0 Z0`,
     `M5`, `(MSG, REMOVE Tn <name> BY HAND)` and `M0`. It comes before the
     next tool's change, or before `M30`. No `G30` is written at the
     unload, by #1594's rule for the end of the program.
   - The next changer tool always changes again (G30, `Tn M6`), also when
     it has the same number as the tool before the hand-loaded one.
6. **Changer capacity.** `machine::check_ops` and the NC simulation's
   machine findings do not count a manual-load tool against
   `tool_count`.

**Why.** This is the smallest change that keeps a wired probe away from the
changer on every post. The one post that the report names writes the
stops. Each other post refuses visibly instead of writing an unsafe `M6`
(Prime Directive). Putting the mark on the tool, and not in the post
options, keeps it with the physical tool for every setup and every post.

**Considered and dropped.**
- A post option (a list of tool numbers): this is not a fact of the post,
  and each setup would have to repeat it.
- Writing a generic stop in the engine for each post: the message word
  (`MSG`, `MSG("...")`, a comment) and the stop differ by dialect. A guess
  can write a stop that a control does not show.
- `M61 Qn` (set the current tool without a change) after the hand load:
  no reading on PathPilot confirms it, so it is not written. The control's
  idea of the tool in the spindle stays the last `M6` tool. The forced
  re-change of the next changer tool (point 5) covers the case where that
  tool has the same number.
- Adding the stops to the other posts that write `M6` (LinuxCNC, Haas,
  Fanuc and others): follow-up work, one post at a time, each with its own
  dialect reading.

**Cost to change later.** A post that wants the stops declares
`manualLoadTools = true` and reads the third argument of `onToolChange`.
The field and the v102 step stay.
