## #7414 - the doors to a tool's numbers lead to the tool library's Tool tab

**Decided.**

- "Edit in tool library" in a saved tool's Properties summary opens the
  tool on the window's **Tool** tab, also when the window is open and was
  left on Recipes or Details. Before, the door kept the last tab
  (`EditorFace::tab`), so the user could land on Recipes and look for the
  flute length there. The rail, the list and the holder view keep their
  behaviour: they keep the last tab, as `EditorFace` keeps it when another
  tool opens (#3894).
- Each geometry row of the summary (diameter or its kind's variant -
  electrode X and Y size, kerf width, wire diameter -, corner radius,
  flute length, shank diameter, shank length, holder) has a small **Edit**
  button. Its accessible name is "Edit <row>". It opens the Tool tab and
  asks the tab to focus the row's field. A ball nose's corner radius is
  half its diameter (#263), so its Edit focuses the Diameter field, and
  its hover says so. The
  Holder row's Edit scrolls to the holder pick; the pick is a searchable
  combo, which takes no focus from a find request.
- The focus reuses the find-a-field request of #6443
  (`layout::field_find`): the summary stores the label on the window's
  editor (`ToolEditorView::focus`), and the editor turns it into the
  request just before the Tool tab draws, so the request is used in the
  same pass, and the Properties summary (whose rows carry the same labels)
  never takes it. No new focus mechanism, nothing that grows.
- The tool shape window's **Profile** tab (Draw holder and Draw cutter)
  has a dimmed, wrapping line: "Diameter, flute length and shank are
  edited on the tool library's Tool tab.", with a small **Open Tool tab**
  button that opens the tool there. It stands at the foot of the controls
  column when that column stands beside the taller points column (240 pt):
  there it adds no height. In a window narrow enough to stack the controls
  over the points (#7413's resizable window), it stands at the foot of the
  tab instead, so it pushes no stacked part down. One egui temp mark of the
  frame says that the column drew it; the line is drawn once either way.
  Only a saved tool gets it; an unsaved draft shows "Add the tool first".
  Dropped: the line under the tab row (first head): it pushed the table
  and the holder line down in #7413's shorter window.
- A summary row's value stands where the other rows' values stand and
  elides in the room that the Edit button leaves (whole on hover); the
  button follows it at the row's right end, so the buttons never widen the
  summary past the Properties pane.
- The new controls go through the form seam's helpers
  (`layout::small_button`, `layout::note`, `layout::list_row_truncated`),
  not raw egui calls (#1122).

**Why.** The issue's "Done means": the door opens the Tool tab; each
geometry row has a way to its edit field; the Profile tab names where the
numbers are edited and opens them. One place for each value stays the
tool library's Tool tab: the summary stays read-only.

**Dropped, left for a follow-up.**

- A pencil glyph in place of the word "Edit": the kit icon set has no
  pencil yet (`KIT_GLYPHS`); a new glyph is a kit-set change of its own.
- "Open on Draw cutter when the user came from a cutter value" (issue,
  expected 3): the Properties doors lead to the Tool tab, not to the shape
  window, so no door comes "from a cutter value" into the shape window.
- A notice that the stick-out does not follow a flute change (issue,
  expected 4): it touches the holder projection draft (#3895), a separate
  change. The assembly group's re-seed note (#3895) already speaks to a
  change of the tool's length under a holder pick; whether it reaches the
  case of the issue is for that follow-up to check.

**With #7202's owner model (#7400).** A field request now belongs to the
page that answers it. The door's request is made for this tool's Tool tab
(`field_find::request_on`), and the Tool tab announces itself before its
rows (`field_find::on_own_page`) only for its own request: a command
search of an operation is never taken or ended by an open library window.
A field that does not take the focus within the frame limit is named on
the status line, as on the operation page. The holder pick (a combo)
claims the focus like the other rows, so its request ends on a held focus
rather than at the frame limit.

**Cost to change later.** Small: the doors are one function
(`tool_summary::open_numbers`), and the focus is one optional label.
