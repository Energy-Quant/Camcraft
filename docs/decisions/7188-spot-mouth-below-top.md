## #7188 - a Z drill's cone is capped at the highest part face within the tool's reach of its holes

**What was decided.** The verify's axial cone check of a Z drill
(`VerifyContext::rim_top_z`, #3451) is now capped at the highest vertex of
any source facet whose XY footprint comes within the tool's nominal radius
(+ 0.001 mm) of a hole's axis, or the hole's stated `entry_z` where that is
higher, the highest over all the operation's holes.
Before, it was the part top. A hole whose mouth stands below the part top
(on a step, beside an island or a boss) is read from its own mouth. The new
function is `operation::rim_top::drill_rim_top`.

**Why.** On the 0.32.0 report, a Ø6.35 90-degree spot 1.5 mm into a Ø6.045
hole with its mouth at Z 10 under a Z 15 model top was held ("move 1 cuts
past the finish surface"). Its cone is Ø3.0 at the mouth. The cap comes from
the facets. A hole's stated `entry_z` can only raise it, never lower it, so
a mistyped or stale mouth can never clear a real wall cut. The declared
hole's own rim is a wall for the containment law (#1057), also where the
model has no such hole: the first quick gate run showed this
(`coarse_rims::the_real_drill_gouges_still_convict_on_a_model_near_the_refusal_bound`,
where a hole stated from Z 20 stands in a cavity floor at Z 10). A wall, a
counterbore or an island face within the tool's reach still caps the cone
at its own top (`spot_under_a_higher_wall_in_the_tool_reach_is_still_held`).

**Safe side.** The cap falls back to the part top (the #3451 reading) when
a hole has no facet within reach, when a facet or an input is not finite,
and when the cap would rise above the part top. A whole facet's highest
vertex is used, even when only part of the facet is within reach. That can
only read the cap higher, which keeps more of the full tool radius.

**Dropped.**
- Reading `Hole::entry_z` alone as the cap: it is editable data and could
  acquit a real wall cut.
- Reading the facets alone: it acquits a drill that is too large for a
  declared hole that the model does not show.
- A cap for each hole (a `rim_top_z` for each rim in `sim`): more exact for
  an operation whose holes have different mouths, but it changes the
  `VerifyContext` type and every construction site. One cap, the highest
  over the holes, stays on the safe side for each hole.

**Cost to change later.** Small. A cap for each hole would replace the one
`rim_top_z` with a slice next to `rims`, and `Radius::at` would pick the
rim that the move stands on.
