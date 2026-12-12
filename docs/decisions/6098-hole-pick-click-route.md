## #6098 - an armed Pick holes owns the viewport click in each pick mode

**What was decided.**

- While Pick holes is armed, a viewport click goes to the hole pick in
  each "Click selects" mode, Models included (`interact::feature_routed`).
  Models is the default mode. Before this change a click in Models mode
  selected the whole model, so no hole could be picked there, and the
  page lost its operation. This is the same rule as the Boundary rows
  (#3335) and the Start/Exit pick (#1448).
- The second click of a double-click leaves an armed Pick holes alone
  (`feature_click::drafts_collecting`). The first click already toggled
  the hole. Without this rule a double-click added the hole and then took
  it out again.
- A click that is on no hole stays refused by name on the status line,
  as every other viewport pick refusal is (Start/Exit, WCS, plane, axis).
  A pick refusal is a reply to one click. It is not a state of a node, so
  it makes no row in the Issues card.

**Why.** The click route is the one gap between the pick rule (#6134,
pinned by direct calls) and a real viewport click. The fix reuses the
routing rule that the other armed pickers already follow.

**What was dropped.**

- Switching the toolbar mode to Faces when Pick holes arms. That changes
  a user setting that the user did not touch, and disarming would have
  to restore it.
- A row in the Issues card for each refused pick. The Issues card holds
  the reasons of node states (docs/ui/structure.md). A refused click is
  not one, and a toast for it waits on the toast work of #6153.
