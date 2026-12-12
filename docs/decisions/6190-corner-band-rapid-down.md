## #6190 - A ball or bull-nose rapid down into its corner band beside a low wall

**What was decided.** In the skin law (`LeaveLaw::cleared_to`,
`crates/sim/src/verify/prior_leave.rs`) the cleared run of a vertical rapid
now starts at its low point `lo`, not one corner radius over it. The band
`lo .. lo + corner` counts as cleared only through a feed near the same XY
(within `FEED_NEAR`) whose lowest height there is at `lo` or below: that
band then starts at `lo` and runs up one flute length over the feed's
highest height there, as before. A feed whose tip stayed above `lo` keeps
its old band (one corner radius over its lowest height up). The rule is
the same for a rapid up and a rapid down. The generator
(`feed_through_skin`) and verify (`convict_rapids_through_leave`) read the
same `skin_top`, so the one change makes the generator plunge-feed such a
rapid and makes verify convict a rapid that stays.

**Why.** The old start `lo + corner` read the rapid's own corner band as
cleared because the full radius only begins there. But the rapid itself is
what sweeps through stock: a ball of radius 5 whose tip stops at Z8 is
4.9 mm wide at Z12, so it drags through a skin 2 mm from its axis that
stands to Z12 (the issue's probe). Nothing of the operation had cut there.
A feed whose tip went at least as low at the same XY had a corner at least
as wide at each height of the band (same tool, same axis, a lower tip), so
everything the rapid's corner reaches, that feed already cut. This is why
a feed at `lo` or below still clears the band and the lift after a pass at
its own height keeps its old reading.

**Considered and dropped.**
- Bound the corner band by the true corner reach (the corner profile
  `r(h)` against the distance of the part at each height). More exact, but
  it needs the part's distance per height inside the disc and a corner
  profile in `camcraft-sim` (none exists there), and it is a new algorithm
  for an `effort:high` fix. The chosen rule is on the safe side of it: it
  can call a skin that the corner would just miss a hit, which costs a
  plunge feed, never a gouge.
- Change only downward rapids. An upward rapid with no feed at its foot has
  the same geometry; treating both alike is simpler and stricter. A lift
  right after a pass at its own height reads as before.

**Existing pins.** None changed. `a_bull_nose_clears_the_full_radius_only_over_its_corner`
and the other `prior_leave` and `skin_lift` pins stay green: their lifts
start where a feed at the same height ended.

**Saved projects.** The scoped skin-law salt of #5680 moves: the stamp now
writes `pocket3d-skin-lift-6190` where it wrote `pocket3d-skin-lift-5680`
(`SKIN_SALT`, `crates/app/src/operation/stamp.rs`). Why: the generator and
verify of a 3D Pocket behind a thicker leave read a new law, so a cache
saved under the 5680 law would load Ok and post the rapid that this change
convicts. With the moved salt that cache reads Stale once and the post
refuses it until a regenerate. The scope stays `thicker_leave_ahead`
(`crates/app/src/rest.rs`): the skin law runs only for a 3D Pocket that
keeps less stock than an operation ahead of it (`generate.rs`, the
`LeaveLaw::of` call and verify's `convict_rapids_through_leave`), so no
other cache can hold output of the old law. Pins: `stamp_skin_tests.rs`,
`a_floor_pass_cache_saved_under_the_5680_law_reads_stale_and_does_not_post`
(a stamp with the 5680 salt bytes reads Stale and does not post) and
`the_6190_salt_moves_only_the_stamps_the_5680_salt_moved`.
Dropped:
- A bump of `GENERATOR_OUTPUT_VERSION`: it is global and makes each cache
  of each kind (the examples too) read Stale for a change of one law in one
  kind. The repository takes a scoped salt for such a change (#5680, #5681,
  #5766).
- A narrower scope to ball and bull-nose tools: a flat end mill (corner 0)
  reads the same skin height under both laws, so its stamp need not move.
  But the scope would then read the tool in the stamp for a one-time
  Stale read of the few flat-tool 3D Pockets behind a thicker leave. The
  superset is the cheap and safe side, as #5680 chose.

**Cost to change later.** One function (`cleared_to`) and its pins. A
finer corner-reach law can replace the start rule without a change to the
callers.
