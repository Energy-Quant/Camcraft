## #5892 - The viewport toolbar starts with the view and orientation controls, and the person edits it

**What was decided.** The floating toolbar at the bottom of the 3D view is
the Display button followed by a person-chosen list of buttons. The default
list is, left to right:

| Button | Command-table row | Reason |
|---|---|---|
| Front view | `view.front` | A standard view: the first thing a person looks for to orient the model (maintainer clarification on #5892). |
| Top view | `view.top` | Same; the plan view a mill job is read from. |
| Right view | `view.right` | Same; with front and top it gives the three views of a drawing. |
| Isometric view | `view.iso` | The one-click 3D overview, kept from the old pill. |
| Orbit tool | `view.orbit` | "Rotate" of the view: latches the drag onto turning the camera. |
| Pan tool | `view.pan` | Moves the view sideways. |
| Zoom tool | `view.zoom` | Moves the camera closer or farther. |
| Frame all | `inspect.frame` | "Zoom to fit": the old pill's fit button and the F key's twin. |

Job commands (Generate `operation.run`, Simulate `inspect.simulate`, Post
`file.post`) are in the catalogue and come after the views only if the person
adds them. The catalogue also offers back, left and bottom views,
perspective/orthographic (`view.projection`), the wireframe switch
(`view.wireframe`) and toolpaths (`inspect.paths`). The bar holds at most 12
buttons so the widest bar still fits a 1024-wide window. Where the pane is
too narrow the bar shows the Display button alone and the Display menu lists
the person's buttons as rows (as it did for the old four).

**Every button runs its command-table command.** The ribbon's own command
where the table has one (Frame, Projection, Paths, Run, Simulate, Post); a new
`Cmd::Nav` row, in the View menu, for the standard views, isometric, the
orbit/pan/zoom tools and the wireframe switch. The toolbar, the menu and the
ribbon run the same `run_cmd`. A command that the ribbon greys out is dim on
the bar and says why on the status line. View state stays immediate-mode and
not undoable (the camera's exemption in AGENTS.md "Everything Is a Command");
Generate and Post are the ribbon's undoable or gated actions.

**Where the choice lives.** The per-user preferences file (`prefs.json`, key
`viewportToolbar`, a list of command-table ids), written at each edit. No
choice is stored while the bar is the default, so a person who never changed
it follows a later default set. An id this build does not know, a repeat and
any button past the limit are left out on read.

**How a person edits it.** Settings > Viewport toolbar: move a button left or
right, remove it, add one from the catalogue, "Reset to defaults". A
right-click on the toolbar opens that page. This replaces a context menu on
the bar: one editor, no second code path.

**Dropped.** The kit's `NavigationBar` and its customiser (SolidCraft
`navigation_bar`): its catalogue is a process-wide `OnceLock` and its slot ids
are the host's to define, with no view slots; CamCraft's pill is its own
code with a fixed hit-test door, so the kit widget would replace the door
and the glyphs for no gain. The kit has no floating view toolbar to mirror.
Section and cutaway toggles: CamCraft has no such view command yet. Move,
Rotate (part) and Pick through stay in the Display menu: they act on the part
or on picking, not on the view. Drag-and-drop reordering: left/right buttons
are keyboard and screen-reader reachable and need no drag state.

**Cost to change later.** The default list is `viewport_toolbar::DEFAULT`; a
button is one `Nav` kind with a table row. No MCP tool is added: the
preference is not a document command; a `source:agent` issue can ask for a
view-set tool.
