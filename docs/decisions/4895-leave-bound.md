## #4895 - The clearing leaves between 0.1995 and 0.205 on the walls, outside the convex corner places (Q13)

**Decided.**

- Lower bound: each clearing move keeps the tool at least the leave minus
  0.0005 from the finished walls (0.1995 for the leave 0.2; control 4).
  It has no exemption.
- The rest is measured from the finish lap: for each tool-centre point of
  the lap (leave 0), the distance to the region that the clearing tool
  centre swept.
- Upper bound outside the convex corner places: the rest is at most the
  leave plus the fit tolerance (0.205 for the controls).
- Upper bound inside a convex corner place: the rest is at most the corner
  rest bound `(leave + rho_c) / sin(theta / 2) - rho_c` plus the fit
  tolerance (theta: the interior angle of the clearing region at the
  vertex; rho_c: the corner round). For control 2: 1.111 + 0.005.
- The convex corner place is defined in `4895-convex-corner-place.md`. The
  finish lap takes the rest there. The finish stage refuses a lap that
  breaks either bound (`FINISH_UNCLEARED`).
- The first revision of this decision exempted "the disc of one tool
  radius about a concave corner". That place did not cover the convex
  corners that the spiral rounds (review of PR #7428), so control 2 failed
  the bound at six places (1.111 on the diagonal). The convex corner place
  replaces it for this guard.

**Why.**

- Decision 11: the strategy leaves exactly the stock to leave. "Exactly"
  needs two bounds.
- The clearing region is the pocket minus (tool radius + leave), so the
  last loop lies on the leave by construction, except where a strategy
  rounds a convex vertex. There the rest is a known function of the round
  and the angle, so the bound stays a bound, not a blanket exemption.
- Even with no round, the rest at a sharp 90 deg vertex is `0.2 x 1.4142 =
  0.283`, above 0.205. Thus the bound needs the corner place for each
  strategy.
- The probe of control 2 (design 6.2): without the place, max rest 1.111
  (fail); with it, 0.200 outside and 1.111 inside (pass).

**Dropped.**

- A lower bound only: the finish lap could meet much more material than
  planned and break the load limit.
- A bound of 0.2 exactly: the arc fit makes small differences.
- No bound inside the corner places: a strategy that leaves a large rest in
  a corner would pass silently.

**Cost to change later.** Low. Two asserts and one formula.
