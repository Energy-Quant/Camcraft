# 7133 - the reach law of a bore touch

## The problem

A bore probe in a slot: the X touches seek walls that stand too far
away, the seek ends in air and the control alarms - but verify said
nothing. `generate_probe` ran three checks (the ball's gouge law, the
stem and body reach law, the search advisory) and none of them judged
whether a touch can reach a wall at all.

## The decision

A new blocking warning `Warning::ProbeReach { at, touch, wall_mm,
limit_mm }` and the law `bore_touch_reach` in
`crates/app/src/operation/probe_op.rs`, hooked into `generate_probe`
as its fourth check.

The reach law: a bore touch travels from the centre to the expected
trip (`radius` less the ball radius) and searches `overtravel` past
it; the slow re-probe from its back-off covers the same budget. A
touch therefore trips only when the nearest surface along its
direction stands within `radius + overtravel` of the centre. A facet
of a coarse mesh stands up to its `excess` off the true wall, so the
excess joins the budget. `wall_mm` is the distance to the nearest
surface the ray finds; it is `None` when the model has no surface in
that direction at all.

Bore mode only - the issue's Done means is its slot case. The
directions and their order are `probing::contacts`' (+X, -X, +Y, -Y);
`at` is the touch's seek move index, so the finding frames the move
that ends in air.

## Alternatives dropped

- **A creation-time refusal** (the `rect_gate` precedent): the facets
  are not known when the operation is made (the model may be imported
  or replaced later), and the Done means asks for a blocking *finding*,
  not a refusal.
- **Extending `stylus_hits`**: different geometry. That law measures a
  swept ball's distance to every facet; this law measures the nearest
  surface along one ray per touch.
- **Covering Boss and RectPocket too**: out of scope - the Done means
  is the bore slot case. Recorded as not exercised in the PR body.
- **Advisory instead of blocking**: a touch that ends in air is a
  machine alarm and the centre is never found; a silent wrong answer
  is the worst failure (Prime Directive).
- **A sentinel distance instead of `Option<f64>`**: "no wall in the
  model" is not a distance, and a finding that invented one would be a
  wrong record.

## Cost to change

One new enum variant (its serde name `probe_reach` joins the project
file contract), seven exhaustive match sites (warning_text,
warned_moves, nc_sim/checks, mcp/job/finding, warning_fold,
check_class), one law and one private ray helper in `probe_op.rs`, one
hook line in `generate_probe`, and one new test sub-module in the
`probe_op` directory suite. No crate dependency changed.