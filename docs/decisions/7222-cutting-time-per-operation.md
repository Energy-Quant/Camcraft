## #7222 - Cutting time by operation: one law, the program that posts, tool changes apart

**Decided.** `program_time` gathers the per-operation estimate of #6108
(`op_time::estimate`, the tool list's time law) over the program that
posts (`active_program::active`). Each operation reports cutting time,
rapid time, the drill-cycle dwells (a part of the cutting time), feed
length, rapid length and its share of the operations' time. The totals
list cutting, rapid and the tool changes apart: the count (the tool
list's transition law) times `TOOL_CHANGE_S`. MCP `get_job` and `post`
return it as `program_time`, `cam.report` (the program summary) returns
the same object, and the setup sheet prints a "CUTTING TIME" section per
setup. A fixed line says what is counted and what is not.

**Why.** The repository already has a per-operation time law (#6108) and
a tool-change allowance; a second model would make the sheet, the tool
list and MCP disagree. An operation that is not current has no time and
is named, never counted as zero (the #6108 rule).

**Considered and dropped.**
- *Rapids from the machine file.* The issue asks for the machine file's
  rapid rates. The tool list's law reads none on purpose (one stated
  rate, 6000 mm/min, so the sheet can say so), and the simulation
  timeline reads per-axis rates. Joining the two is #5760 (one model for
  the tool list and the timeline, with acceleration). This PR keeps the
  one law and says in the label that the machine file's rates are not
  read. Cost to change later: `tool_list::tally` takes the rates; every
  surface here follows.
- *The machine file's tool-change time.* No machine file has such a
  field; the 20 s allowance stands and the label names it. A field would
  be a machine-file schema change (post crate), left for a follow-up.
- *Air-cut length.* Needs the stock simulation per move; not cheap and
  not computed here. Left for a follow-up.
- *The operation page in the GUI.* The page already shows "est m:ss"
  (#6108); a breakdown there is UI-kit work during the UI migration, left
  for a second PR.
- *Dwells outside the cycle record and acceleration.* Not in the path,
  so not counted; the label says so.
