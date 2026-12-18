## #7470 - A radial stepdown on Rotary Flow, skipping air

**Decided.** Rotary Flow takes an optional `stepdown` (mm, radial) and an
optional `max_passes`. With no stepdown, nothing changes: the generate arm
calls `rotary_flow_leave` as before, so the NC is the same bit for bit. With
a stepdown, the arm calls `rotary_flow_ladder`
(`motion::multiaxis::rotary_flow_ladder`). It plans the flow pattern once
per level, deepest level last, and joins the levels on the clearance
cylinder.

- **The level law (#7512 folded in).** Every level is the operation's own
  finishing plan at its stock to leave `s` (#7409's grown-ball plan, ball
  `r + s`, tips laid down by `s`), with each ball centre held outside a
  cylinder about the axis.
  - Level `k` of `n` (0 at the top) holds the ball's lowest point outside
    the floor `F_k = R - (k + 1) * stepdown`. `R` is the stock's outer
    radius. A centre nearer the axis than `F_k + r` moves out along the
    line from the axis through it: its azimuth about the axis and its place
    along the axis stay. Under a lateral shift the station it reads in the
    shifted frame turns slightly (`rotary_ladder::level_floors`,
    `Air::hold`).
  - The last level holds nothing: it is the finishing plan.
  - So at every station the ball's lowest point on level `k` is
    `max(part + s, F_k)`, and on the level above it is
    `max(part + s, F_(k-1))`. The difference is at most one stepdown. No
    level cuts deeper than the stepdown radially, at any station.
  - This holds in a groove the upper levels could not enter, at a shoulder,
    and on the open diameter. Between two stations the chord sags inward by
    its own sagitta, as every chord does.
  - This is Rotary Offset's rho law, applied to the flow pattern.
- **Why not pure offset levels.** The first version planned level `k` as
  the part grown by `a_k = s + (n - 1 - k) * stepdown`. A feature narrower
  than the grown ball is bridged by every upper level. The first level whose
  ball fits then drops to the floor in one pass. In a 3 mm ring groove 4 mm
  deep, a d2.5 ball at a 1 mm stepdown cut 4.43 mm radially in one pass.
  - The kernel's guard proves only against the part.
  - Verify reads only the shank and holder. With long enough flutes it had
    nothing to say, so the program posted.
  - A floor under an offset level does not fix it: the offset level never
    reaches the floor in the groove. The levels must all ride the same
    finishing plan, held at their own floor.
- **The top of the ladder** comes from the setup's stock: its outer radius
  `R` about the axis the operation turns about (stated or fitted), as
  Rotary Offset reads it (M13.8).
  - The depth to clear is `D = R - rho_low`. `rho_low` is the lowest part
    radius under the finishing plan: each ball centre's radius about the
    axis, less `r + s`. That is a lower bound for the surface it touches.
  - Then `n = max(1, ceil((D - s) / stepdown))`.
  - The top level cuts at most one stepdown into the stock.
  - The last level is the finishing plan, and it stands at most one
    stepdown inside the floor of the level above it.
- **Max passes** caps `n`.
  - A ladder that needs more levels than the cap is refused by name
    ("needs N levels ... raise max passes or the stepdown"). It is not
    squeezed into fewer levels: fewer levels would cut deeper than the
    stepdown, and the user asked for the stepdown.
  - A ladder of more than 200 levels is also refused, as Rotary Offset's
    pass budget does.
  - A cap with no stepdown caps nothing, so it is refused by name at the
    door ("max_passes caps the stepdown's levels"). The UI clears the cap
    when the stepdown goes back to one pass. So no file, digest or MCP
    patch holds a cap that does nothing.
- **Air, the first test: outside the blank.** A move on a level is air when
  the real ball, swept along it, stays outside the setup stock. The test
  reads the stock as its enclosing cylinder about the axis (radius `R`, the
  stock's farthest vertex). A move is air when
  `min over the move of the centre's distance to the axis - r - drift > R`.
  - `drift = r * (1 - cos(theta / 2))` bounds how far the controller's
    interpolated ball leaves the chord between the two centres (the guard's
    own `axis_drift` law).
  - `theta` bounds the turn of the pose: the turn of the two station
    radials, plus `2 * (|lead| + |lag|)`. The lean law keeps each pose
    within `|lead| + |lag|` of its radial.
  - The distance from a straight chord to the axis is read exactly: a chord
    dips toward the axis between its ends.
  - An arc is never air. Arcs come only from the spiral styles, which a
    stepdown refuses (below).
  - The stock left by the earlier levels and by the setup's earlier
    operations always lies inside the blank. So this test never skips a
    move that has stock on it.
- **Air, the second test: what the level above already cut.** With no lead
  and no lag, a pose is the station radial of its own end centre
  (`command_axis` turns it by 0). The move between two centres is then a
  function of those two centres alone.
  - A level-`k` move whose two centres both stand outside `F_(k-1) + r`
    was not held on level `k - 1` either. It is that level's own move: the
    same ball swept the same way. Level `k - 1` cut it, or skipped it for
    one of these same two reasons. So it holds no stock, and level `k`
    skips it.
  - With a lead or a lag, the pose reads the travel too. A move's start
    pose could then differ from the level above's where a neighbour was
    held differently, so this test is off and only the blank test skips.
  - Each level then feeds only where its own floor binds or where the
    level above's did: the finished stretch is cut once, by the first
    level that reaches it. With a lean, the deeper levels feed along those
    stretches again, in air, at cutting feed. That is safe, but slow.
- **Air spans and dropped levels.** Each held pass is cut into spans: the
  runs of moves that are not air. A pass with no span is not cut. A level
  with no span is dropped, and the notes name it. The notes give the level
  count, the stepdown, each level's floor, and the moves each level
  skipped.
- **The link between spans** is the kernel's own Lift link, as between two
  passes: a feed retract along the radial to the hop cylinder, a rapid
  index on that cylinder, and a plunge along the next span's radial. It is
  never a feed through stock.
  - With a stepdown, the hop and clearance cylinders are raised where
    needed. The ball centre stands at least `max(R + r, rho_mesh + r + s)`
    plus two chord budgets (the index's own sagitta) off the axis. That is
    clear of the stock, and clear of the part for the planned ball. The
    note says so.
  - A rapid then never meets the blank. Levels join with a rapid index on
    that clearance cylinder.
  - Pinned where the stock term binds (blank 10.5, ball 2: 12.5 against
    the part's 12.3 and the user's 12).
- **The spiral styles are refused with a stepdown.** A spiral keeps the
  tool in the cut across passes, so the passes cannot be split into spans.
  "Rotary Flow: a stepdown needs the Lift link style" is the refusal, and
  the Lift style is the way back. The tangential leads (#6762) still apply
  at every Lift hop.
- **Each level is proved.**
  - In the kernel, every level is planned and proved by `prove_path` with
    the ball grown by `s`, against the part offset by the stock to leave.
    The hold moves a centre only outward along its radial. Where that would
    bring the ball into the part (an undercut), the guard refuses it by
    name. The joined program is proved again with the real ball against
    the bare part.
  - Verify's radial field law (`sim::verify::rotary_hits`) carves the stock
    move by move with the real cutter. It judges each move's shank and
    holder against the stock every earlier move left, the earlier levels
    of this operation included. Where the levels cover the stock, the
    shank above a short flute no longer meets it. On the test bar, a 2 mm
    flute in 4 mm of stock strikes on fewer than half as many moves at a
    1 mm stepdown as in one full-depth pass (pinned:
    `the_levels_strike_the_shank_less_than_a_full_depth_pass` in
    `crates/app/tests/rotary_flow_stepdown.rs`).
  - The envelope law (f) reads `ball_leave = s`. Every level rides at or
    outside the finishing plan, so it judges the whole ladder.
- **Limits.**
  - Stock that no level covers (beside a band that does not wrap the whole
    part) stays at full height. A deep level's shank meets that wall as a
    full-depth pass does. Verify's ShankHit (or HolderHit) names it and
    blocks the post. The guide says so.
  - The depth bound is radial. On a wall that slopes across the pass, the
    ball also engages sideways as it does on any finishing pass. Load is
    not modelled; a tool-load law is not part of this change.
  - With a lead or a lag only the blank skips air (above).
  - A lead the finishing plan proves, the ladder plans. Past that, the
    guard refuses the level by name.
- **The stock the arm reads** is the job's own stock reading
  (`stock_facets`): the setup's stock mesh, or the carried stock where the
  setup carries one. A stepdown with no stock is refused by name: the
  ladder has no top to read.
- **The door.**
  - A stepdown that is not finite or not above 0 is refused by name
    ("stepdown must be greater than 0").
  - A max passes below 1 is refused ("max_passes must be 1 or more"), and
    so is a cap with no stepdown.
  - The refusal is at the command, in MCP, in the project reader, and
    again in the kernel.
- **File, digest, MCP.** The keys are written only when set, so an old
  project resaves byte for byte. The staleness digest adds bytes only when
  a value is set. MCP takes both fields through the generic params patch.
- **Shaped for Guided and Parallel (#7471, #7472).** The level law
  (`allowances`, `level_floors`), the hold and the air tests live in
  `rotary_ladder`, and they read only an axis, a stock radius, a ball and
  the floors, not Flow's params. `rotary_flow_ladder` composes them for
  Flow. The Flow-specific part is the span split in the pass family
  (`rotary_flow_family`).

**Dropped.**
- Pure offset levels: they slot a groove in one pass (above).
- Measuring each offset level's depth and refusing where it passes the
  stepdown. That would refuse every grooved part rather than cut it. The
  hold cuts it, and it holds the bound by construction.
- Reading the stock left by the setup's earlier operations, and a
  per-station profile of the blank (a stepped or box blank read tighter).
  This is a follow-up: "Rotary Flow stepdown: skip air against the
  in-process stock of the setup's earlier operations". It needs the setup
  simulation in the generate arm and a carved-stock query in the kernel.
  The enclosing cylinder is conservative.
- The retrace skip under a lead or a lag. It would need each move's start
  pose compared with the level above's, so it is in the same follow-up.
  The `still` gate is pinned: with a lead or a lag alone, no level skips a
  move on a round blank.
- Planning the pattern once and holding it per level. Each level now
  re-plans the same flow pattern, so a run takes about `n` times one
  pass's planning (13.8 s against 1.6 s on the user's oval at a 0.508 mm
  stepdown). The plan does not depend on the level: only the hold and the
  air tests do. Planning once, then holding and splitting each level's
  copy, is a follow-up: "Rotary Flow stepdown: plan the pattern once and
  hold it per level". It must give the same program, move for move.
- Squeezing a ladder that needs more levels than max passes. That would
  cut more than the stepdown, silently.
- A spiral style on the roughing levels with Lift spans. That mixes two
  link laws in one program. A finishing operation with the spiral after a
  stepdown roughing operation does the same job.

**Cost to change later.** The in-process stock reading replaces the air
test's body (one predicate) and adds a stock argument. The ladder, the hold,
the links and the file are unchanged. Guided and Parallel need their own
span split, but they reuse the level law, the hold, the air tests and the
join.
