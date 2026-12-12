## #5680 - A 3D Pocket link beside a wall an earlier operation left stock on feeds through that stock, and verify convicts a rapid through it

**What was decided.** The "skin law" of a 3D Pocket holds when the
operations ahead of it in the setup left more stock on the walls than this
3D Pocket keeps. The leave ahead is the largest `stock_to_leave` of the
cutting operations ahead, compared with this operation's own. Under that
law:

- **What the operation cleared itself.**
  - Each feed of the path clears the skin at the spots it passed within
    0.05 mm in XY. At each spot it clears the full radius in a band from
    one corner radius over its own height up to one flute length over it.
    The corner radius is a bull nose's corner, a ball's whole radius, or
    nothing for a flat end mill. Below its corner the edge does not reach
    the full radius.
  - The bands of the feeds before a vertical rapid add up from one corner
    radius over the rapid's lower end, and stop at the first gap. That
    height is what this operation cleared at the rapid's axis.
- **Generator.**
  - Each vertical rapid of the path is read against the part: a pass-end
    lift, a level link, the exit or a drop.
  - The cutter's edge is in the skin when part material within
    `tool radius + leave ahead` of the axis stands above that cleared
    height, and the rapid's flutes (one flute length over its tip) reach
    above it.
  - Such a rapid becomes a feed at the plunge feed up to 1 mm above the
    skin, then a rapid for the rest of the way. The 3D Pocket carries no
    retract feed, so up and down both run at the plunge feed.
  - The end points and the line stay the same.
  - The skin's top is the part top plus the leave ahead, or the rest
    grid's highest column within that reach, whichever is higher.
  - The path carries a note that says so.
  - A rapid that has no usable feed stays as it is. So does a link whose
    upper end is inside the skin (a retract plane set under the skin's
    top): it cannot leave the skin at feed, and the hop after it would
    run through the skin anyway. Verify then refuses it by name.
- **Verify.**
  - The same law runs after the other rapid laws. A vertical rapid
    through the skin is convicted as `rapid_in_stock`
    (`Warning::RapidInStock`), which blocks the post.
  - No prior-grid acquittal runs after it.
  - One tolerance (`VERTICAL_TOL`, 1e-6 mm in XY) says which rapids are
    vertical, for both the generator and verify.

**Why.**
- **Exact facets, not the rest grid.** The rest grid's cell is an eighth
  of the smallest tool radius ahead (3.125 mm for the issue's D50). It
  cannot hold a 0.3 mm or a 2 mm skin. So the law reads the part's exact
  facets: the skin is within the leave of the part.
- **The path's own feeds, not its Top.** The operation's Top does not say
  what the operation cleared. Behind a rough, the rest mask does not see
  the skin either, so a 3D Pocket from a Top above the wall skips the
  levels beside it. The pre-review's case shows this: a Top of 80 cut only
  at Z75 and Z15.001 beside the tower. The gap is between them.
- **Good paths stay as they are.** A path whose levels rode the wall
  without a gap (stepdown under the flute length) cleared the skin itself.
  It stays byte for byte. No catalog `.nc` moved.
- **Feed, not a step-off.** A feed through the skin is what the shop does
  when it cannot step off. It keeps the move on the same line, so no new
  collision or crossing can appear.

**Considered and dropped.**
- Taking the operation's Top as the floor of the law (the first version
  of this PR). It hides the skin behind a Top at or above the wall, as
  above.
- Stepping off the wall sideways before the lift. This needs a free
  direction at every pass end, which is a new linking algorithm for each
  strategy, and the step itself could cross the skin.
- Reading the skin from the rest grid alone. It is too coarse, as the
  numbers above show.
- A new warning variant. `rapid_in_stock` already names the fault and
  already blocks the post on every surface: the post refusal, MCP and the
  UI.
- Applying the law to other operation kinds. A contour or finish rides
  the wall in its own way. This stays limited to the 3D Pocket, the kind
  of the issue.

**Known limits.**
- **The largest leave ahead.** The law takes the largest leave in the
  program ahead. If a later operation ahead already removed that skin, the
  link is fed where a rapid would have been safe. This is slower, never
  unsafe.
- **Feeds counted only near the axis, a 0.05 mm bound.** A feed of the
  operation counts only where it passed within 0.05 mm (`FEED_NEAR`) of
  the rapid's axis.
  - The bound is two-sided. A level that rode up to 0.05 mm farther from
    the wall than the rapid's axis counts as clearing. Its edge stopped up
    to 0.05 mm short of the wall, so a strip of skin at most that thick can
    stay where the rapid's edge runs. This is accepted: it is far below
    the skins the law exists for (0.3 mm and 2 mm in the issue) and within
    the tolerance of the rings' offset curves.
  - On a drafted wall the levels above pass more than 0.05 mm off, so
    their bands do not count, and the link is fed. That side is slower,
    never unsafe.
- **Horizontal rapids are outside the law.** A retract plane set low
  (above the Top, but inside the skin) gives horizontal hops through the
  skin. The existing rapid laws convict those as `rapid_in_stock`. The skin
  law convicts the vertical lifts to that plane, which the generator
  leaves. The post is refused by name, not passed. Choose a retract plane
  above the skin, or the clearance plane.
- **Posed operations.** A posed (tilted) operation reads no prior, so the
  law does not run for it.

**Saved projects.** The stamp has a scoped salt (`pocket3d-skin-lift-5680`)
for a 3D Pocket that keeps less stock than an operation that cut ahead of
it. That is the only case whose output or verdict the law can change. A
cache saved before this change in that case reads Stale once and never
posts the old rapids. Every other cache keeps its stamp, the example
catalog's included (its 3D Pockets keep the leave of the one ahead, or have
none ahead). The global `GENERATOR_OUTPUT_VERSION` is not bumped, so no
other kind churns.

**Cost to change later.** Small. One function each in
`camcraft-motion::machining3d::skin_lift` and
`camcraft-sim::verify::prior_leave`, plus two calls in the 3D Pocket arm
and the verify block of `generate.rs`.
