## #6570 - Machines window (slice 1)

**Decided.** Machine selection and setup move from the Properties page to a
non-modal Machines window. The left column holds the machine page of one
setup (own or document machine, library pick, overview, Load, Edit, Clear,
rotary and trunnion sections). The right column holds the machine catalogue
with "Use for this setup". The window state is `MachinesPane::window`
(`None` closed, `Some(setup)` open). It is view state: it is not saved and
not undoable. Each change in the window is the same undoable command as
before. Properties shows one line that points to the window and no machine
control.

**Doors.** The Browser Machine node, the Browser View menu ("Machines..."),
the Issues card ("Choose machine") and the gate route open the window
through `actions::target(SetupNode(_, Machine))`. That target does not
change the Properties subject.

**Why.** The issue asks for a machine library in its own window, and for no
machine control in Properties. One target function opens the window for each
door, so no door can bring the page back into Properties.

**Dropped for this slice.** The dock Machines tab and the View > Machines
toggle stay for now. The Browser setup-row drop-down with favourites and
"Open library..." are not built. A later slice of #6570 does them.

**Test change.** Each test that read the machine page in Properties now
reads the window's left column. Tests that pick from a combo with real
pointer events use `run_steps`, because `Harness::run` does not settle while
the window is open. A window that is open stays over the right side of the
dock, so a test that works in Properties closes it with Escape first.

**Cost to change.** Low: the window is one function over the old page body.
