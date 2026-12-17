## #7235 - The cut time of a deep (G83) cycle counts only the fed depth

**Decided.** The cut-time estimate (`est_cut_s` of `get_job`, the tool
list and the setup sheet, all through `tool_list::tally`) counts the
re-approach of each deep (G83) peck as rapid, not as feed. In the moves of
a deep cycle (`first_move` up to the next cycle), the part of a vertical
plunge above the deepest Z that the cycle has already cut moves from the
cut sum and the cut seconds to the rapid sum and the rapid seconds. The
fed depth of one hole is now R to the bottom once.

**Why.** A control runs G83 as feed to the peck depth, rapid out to R and
rapid back down to the depth already cut (RS-274/NGC G83; LinuxCNC's
G-code reference). The chain feeds each peck from R, so the estimate
counted the re-approach as feed. On the issue's hole this gave 21.6 s
where the posted cycle feeds 3.6 s.

**Considered and dropped.**
- Change the move chain (`motion::drilling::cycle`) so that each peck
  returns at rapid. The chain is the truth for verification, simulation
  and expanded posts, and the conformance mirror and goldens pin it. That
  is a larger change under the safety floor for a time estimate. It stays
  possible later.
- Change Peck (G73) too. A G73 retract is a short hop, and the control
  feeds again from the top of the hop. The chain already feeds only the
  hop plus the new depth, so it matches.
- Model the small clearance above the last depth that a control keeps
  before it feeds again. The value belongs to the control (a parameter),
  and the estimate does not know it. The difference is a fraction of a
  second for each peck.

**Not changed.** The simulation timeline (`sim::move_secs`) still reads
the chain as it is, so its play time for a deep hole stays longer than
the estimate.

**Cost to change later.** One function in `crates/app/src/tool_list.rs`
(`deep_reapproach`) and its pin
(`crates/app/tests/mcp/drill_deep_time_7235.rs`).
