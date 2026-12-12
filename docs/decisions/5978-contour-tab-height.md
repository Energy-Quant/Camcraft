## #5978 - a 2D Contour tab taller than the cut depth is refused

**Decided.** A 2D Contour with tabs is refused when the tab height is more
than the cut depth (top minus bottom, resolved heights), with 1e-6 mm of
float tolerance. The rule is one function,
`camcraft_motion::machining2d::tab_depth_refusal`. Two places ask it: the
command door (`heights_gate`: create, parameter edit, retype, source change)
and `ContourParams::validate`. With no tabs, the tab height is not read.

**Why.** The issue asks for the refusal at command creation. The generator
also refuses, because a saved document can hold the tall tab, and a later
stock or model change can make the cut shallower than the tab. A tab inside
the cut stands at or below Top Z. The retract plane is at or above Top Z, so
the tab hop cannot rise above the clearance plane.

**Dropped.**
- Clamp the tab hop to the clearance plane in the generator. The rapid then
  runs through the tab that `tab_height` describes, and no one is told.
- Refuse only a tab top above the clearance plane. The issue asks for the
  cut depth.
- Skip the rule for open chains, which are cut without tabs. One rule for the
  door and the generator is simpler. Set the tab count to 0.

**Changed behaviour.** A document with a tab above the cut depth but below
the clearance plane made a safe path before. It now gets no path until the
tab height is lowered. Two tests pinned the old behaviour and now pin the
refusal: `contour_hop_rides_the_tall_tab_top` (renamed
`contour_hop_stays_on_the_retract_plane_with_tabs`) and
`a_tab_as_tall_as_the_cut_adds_no_level`.

**Cost to change later.** Low: one function and its two callers.
