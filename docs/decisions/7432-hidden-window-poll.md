## #7432 - A hidden window still takes over finished imports and generations

**Decided.** While the window is occluded (minimised or covered) and an
import or a generation is busy (one job, the queue or a "Regenerate all"
batch), the native event loop's `about_to_wait` calls
`hidden_poll::wake`. It runs the two worker polls of `drain_actions`
(`State::poll_workers`: import, then generation, which also lands a batch
round and starts the next one) and asks winit to wake again in 50 ms
(`ControlFlow::WaitUntil`). When no worker is busy it polls nothing and
the loop waits for an event, as before. A visible window is unchanged: the
frame polls, and the timer adds nothing to a drawn frame.

**Why.** The frame was the only place where the workers were polled, and
`draw()` returns at once when the window is occluded. 50 ms is the frame
timer's own import interval (`view_pass::redraw_delay`), so a hidden result
lands as soon as a visible one would.

**Dropped.**
- Run the whole `drain_actions` while hidden: it also answers MCP calls,
  checks linked models and refreshes page state. Those are wider than this
  issue and some of them only matter to a drawn page. The narrow poll can
  be widened later in one place (`poll_workers`).
- Draw while hidden: the surface reports occluded on some platforms and
  the frame cost is spent for nothing.
- Wait for the post timer of the #7054 work: that branch is not on `main`.
  The background post can join `hidden_poll::busy` and `poll_workers` when
  it lands.

**Cost to change.** Small: one function and one branch of `about_to_wait`.

Agent: rock-tnancy · mkinney
