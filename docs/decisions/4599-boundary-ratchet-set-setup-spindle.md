## #4599 - boundary ratchet: one counted execute site for `set_setup_spindle`

**What was decided** (maintainer answer to the worker ASK, coor seq 95598,
2026-12-16T13:26Z; the ASK was coor seq 95558 and the comment on PR #4600):
raise `history_execute_sites` in `xtask/boundary-baseline.txt` by one,
295 -> 296, for the one new site of the refresh of PR #4600:
`env.history.execute` in the MCP tool `set_setup_spindle`
(`crates/app/src/mcp/spindle_tools.rs`). The exception is one counted
exception, for #4600 only, until the dispatcher of #6875 moves the MCP
execute sites; its PR lowers the baseline with
`cargo xtask boundary --lower` and the exception ends then.

**Why**: the PR adds one new state-changing MCP tool. Every such tool calls
`env.history.execute` directly; the sibling tools all use the same pattern.
The boundary checker of #6886 landed on main after this PR forked, so its
own reviewed site reads as a new one. The dispatcher of #6875, the only
path the counter exempts, does not exist yet, so a new MCP door cannot
avoid one counted site.

**Considered and dropped**:
- Holding the push until the #6875 dispatcher lands: it blocks a shipped
  setup-spindle feature on a counter with no alternative path yet.
- Hiding the site behind a shared MCP helper: it would lower the count by
  hiding sites from the counter, not by removing a bypass (the same
  reason #7228 dropped it).

**Cost to change later**: none extra. The dispatcher of #6875 moves this
site too, and its PR lowers the baseline.