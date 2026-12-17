## #6918 - Tilted plane (3+2): Tool axis A and B from a picked face

**Decided.** The Tilted plane (3+2) group gets a "Pick a face" button. A
click on one flat face of a part writes Tool axis A and Tool axis B into
the page draft, so the tool stands along the face's outward normal. The
fields stay editable; Apply stores the draft through the existing
`EditOperationParams`, so the pick and the Apply are one undo step. The
MCP tool `set_tilt_from_face` does the same edit as one undoable command.

**The letters.** `cl::tilt_letters` is the exact inverse of
`angles_to_axis` with C at zero (the frame that `Tilt::frame` builds and
the generators read): A = asin(-ny) in -90..90, B = atan2(nx, nz). On top
of `axis_to_angles` it reads a component under 1e-12 as zero (the frame
basis's own dust floor), reads the face opposite the top as B 180 (never
-180, the bound that `Tilt`'s refusal names), writes no negative zero, and
refuses letters that do not rebuild the axis to 1e-9 rad. A second
convention was not added. Every unit direction has letters inside the
bounds of `Tilt`, so no pick is refused for its angles.

**The frame.** The normal is read in the operation's setup frame: the
face's document pose, then the setup's part alignment (`Datum::through`
with `setup_align::alignment`), the frame `OpFrame` reads the part in.

**Plane origin (point to decide).** The pick does not change the Plane
origin. The page says so under the button, with the face's distance from
the origin along the tool axis. Why: on a rotary table the user keeps the
origin on the rotary centreline, and the issue asks that the origin never
moves without a sign. Dropped for now: an option that puts the origin on
the picked face. Cost to add it later: one check box and one line in the
pick; no file change.

**Tilt off: the page and MCP differ (on purpose).** On the page, a pick
while the Tilted plane check box is off is refused by name and changes
nothing: the user turns the tilt on first and sees its origin. The MCP
tool `set_tilt_from_face` instead turns a tilt on at the origin
[0, 0, 0], as the page's check box does, because an agent has no check
box to tick first; its tool description says so, and the returned
`origin` shows it.

**Heights (point to decide).** The face's height from the Plane origin
along the tool axis is shown (page) and returned (`face_height`, MCP). It
is not offered as the Top height. Why: the heights have their own
references (`Height` from stock, model, selection), and a silent write of
Top from a pick would move a second field without a sign. Open: a button
that offers it.

**Link to the model (point to decide).** The pick stores the angles only.
A later change of the model does not change the tilt, and the operation
does not go stale from the face. Why: the file format and the stale law
stay as they are, and the stored letters stay the one claim
(`Tilt`: "the letters ARE the claim"). Cost to change later: a stored
face reference in `Tilt` (a project-format step) and a stale rule.

**Refusals.** The face reader of the plane lay (`plane::datum_of`) is
reused, so an edge, a vertex, a curved face, a degenerate face, a face with
no area, a fixture face, and a face of an open, inside-out, mixed or
non-manifold body are refused by name with the same words. A refused
click leaves the draft's letters as they were. A machine that cannot
reach the letters is still refused at the post (unchanged): the page does
not guess the machine's reach, because the post's tilt-chain solver
(`post::machine::tilt_chain`) owns it and a table that spins C can reach a
B pose.

**Not done here (the issue's optional picks).** The axis of a cylinder
wall, three points, two straight edges, and a straight edge as the tool
direction. They can reuse `cl::tilt_letters` with another direction
reader.
