## #6571 - Post process window (slice 1)

**Decided.** Post selection and setup move from the Properties page to a
non-modal Post process window. The window holds what the Post page held: the
own or document choice of the post, the post picker with Refresh and Load,
the program units, the output and program options, the post's own script
options and the Agie inspection section. The window state is
`State::post_window` (`None` closed, `Some(setup)` open). It is view state:
it is not saved and not undoable. Each change in the window is the same
undoable command as before. Properties shows one line that points to the
window and no post control.

**Doors.** The Browser Post node, the Browser View menu ("Post process...")
and the Issues card ("Choose post", "Set separation") open the window
through `actions::target(SetupNode(_, Post))`. That target does not change
the Properties subject. It follows the pattern of the Machines window
(#6570).

**Why.** The owner direction on the issue: posts are chosen from their own
window, and Properties shows no post picker. One target function opens the
window for each door, so no door can bring the page back into Properties.

**Dropped for this slice.** The existing floating Post dialog (output
folder, file name, preview, Operations tab) stays as it is; it has its own
open PR (#7067). A later slice joins the output step, the held reasons and
the preview into this window. The post manager (list of installed posts,
per-machine option defaults, import and duplicate), and the Browser setup-row
drop-down with favourites and "Open library..." are later slices. The post
name is not shown in the Properties setup summary line: the owner said that
Properties shows no post control, and a text-only name needs the summary line
that a later slice adds.

**Test change.** Each test that read the Post page in Properties now reads the
window. Tests that draw the page body directly call `setup_pages::post_body`.
Tests that set `ui_target` to the Post node now open the window. A pointer
helper that waits for rest does not settle while a window fades in, so
`setup_mount_pages::pick` clicks through the node instead.

**Cost to change.** Low: the window is one function over the old page body.
