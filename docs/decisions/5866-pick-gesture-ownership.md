# 5866 - the collecting pick mode owns viewport gestures

Unattended choices of worker-5866 (issue #5866).

## Context

`op_pick_locked` (click lock) and `box_pick::armed` (Ctrl/Shift box select)
each kept their own list of pick drafts. The lists differed. `box_pick::armed`
did not check the Leads-tab Start/Exit pick, so a modified box drag in Edge or
Face mode while Start/Exit collected queued `SetOperationGeometry` and changed
the machining geometry.

## Decisions

1. **One source of truth.** `pick_collectors` now has `Collector::collecting`
   (the existing `collecting()` predicate of each draft, so paused drafts do not
   count), `current(state)`, and `Collector::accepts(Gesture)` with
   `Gesture::{Click, BoxDrag}`. The click lock and the box arming ask
   `owner_accepts`. Neither keeps its own draft list any more.
2. **Every collector takes a click; none takes the box drag.** The box only
   writes the open operation's machining geometry, and no collector's draft is
   that geometry. While a collector collects, a modified drag is not armed as a
   box, so it falls back to camera orbit (the normal drag). It is not swallowed.
3. **The click lock now also opens for Cylinder, Origin, WireSync and
   WcsAnchor.** Before, those four were missing from `op_pick_locked`. With an
   operation open off its Geometry tab, their clicks were dropped as "picking
   is off". `feature_click::click` already sends a click to the collecting draft
   before it reaches operation geometry (and `wcs_circle_pick::take_click` runs
   before the lock), so opening the lock cannot change machining geometry. This
   follows the issue's rule: the active collector owns the gesture.
4. **`feature_routed` is unchanged.** It decides whether a Model-mode click goes
   through the feature pick. That is a separate question (which kinds a click
   resolves to), outside the scope of this issue.
5. **A paused draft keeps working.** A Start/Exit pick that is armed while its
   Leads tab is hidden is paused (`start_exit_pick::collecting` is false). On
   the Geometry tab the ordinary box select then works, and the draft resumes
   when Leads shows again.
