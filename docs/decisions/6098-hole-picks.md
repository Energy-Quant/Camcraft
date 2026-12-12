## #6098 - one picked hole in or out of a Drill, Bore or Thread list

**What was decided.**

- A pick resolves to a hole through the existing mesh recogniser of the
  operation's own source (`holes_of`, or `bosses_of` for an external
  Thread), the same list that Detect holes stores. The pick point only
  chooses which recognised hole: its centre, its axis (Z) and its
  diameter come from recognition, never from the click. A pick is on a
  hole when it lies within 0.05 mm plus 5 % of the radius of the round
  wall, between the floor and the mouth (the round edges included). A
  point inside the circle (a floor, a flat face) is not on it.
- A pick on no recognised hole, on the walls of two holes at once, on a
  model that is not the operation's source, or with no finite position is
  refused by name and changes nothing. A pick in the viewport is also
  refused when the active setup aligns the part differently from the
  operation's setup, because the viewport picks in the active setup's
  frame.
- Removal matches the pick against the operation's own list, so a hole
  that came from Detect holes or from numbers can be taken out one at a
  time.
- A pick never moves the cut order's start or exit point (#3328) to
  another hole. The hole under each point (the #3328 rule,
  `drilling::hole_under`) is read before and after the pick. A pick is
  refused by name when it would take that hole out (the last hole of the
  list included), or when the point would then be on a different hole
  (an added hole nearer the point, or overlapping circles). We chose a
  refusal over clearing the point: a cleared point changes the cut order
  without the user's word, and the refusal says which point to clear or
  move.
- Add reads the kind's rules on the new hole alone: a Bore refuses a hole
  its tool's ring cannot make (#1556), and a Drill's note for a hole wider
  than its drill (#2496) goes into the status line or the MCP answer. No
  hole already in the list is dropped or changed by a pick.
- The list is committed as one undoable `EditOperationParams`, as Detect
  holes does. The viewport pick builds on the STORED operation and changes
  only its hole list. While the page holds edits that are not applied (the
  parameters, the boundary or the tool differ from the operation), a pick
  is refused by name: a pick then neither commits those edits nor drops
  them (the page reloads from the operation after each landed command).
  The UI uses a new `CommandKind::PickedHole` only to say what
  the pick did in the status line. MCP gets `add_picked_hole` and
  `remove_picked_hole`; the Geometry tab of Drill, Bore and Thread gets a
  "Pick holes" toggle button, and while it is armed a plain click toggles
  the one hole under it. The pick stays armed while the page reloads
  after each landed pick, and leaving the Geometry tab stops it.

**Why.** The recogniser already gives position, axis and diameter for a
Z-axis hole, so the list cannot get an axis or a diameter from the click
by construction. The hole list, the project file and the stamp are
unchanged: a saved project loads and generates as before, and an edited
list makes the operation stale through the existing hole digest.

**Considered and dropped.**

- A B-rep cylinder pick (face id to STEP surface): exact, but it needs the
  STEP faces kept on the operation and a new resolver; the mesh recogniser
  is the rule that generation already trusts.
- Writing the pick into the page draft until Apply: one landed command for
  each pick matches Detect holes and gives one undo step for each hole.
- Building the pick on the page draft (as Detect holes does): a pick would
  then commit unapplied edits to other fields without a word.
- Clearing a start or exit point whose hole is taken out: see above.
- A double-click to pick all coaxial holes: not needed for the Done-means;
  the plain click toggles one hole.

**Cost to change later.** The tolerance constants and the frame refusal
live in `crates/app/src/operation/hole_pick.rs`; the UI and MCP call the
same function.
