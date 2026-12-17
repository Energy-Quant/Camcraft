## #7424 - red main: the v63 Pocket Adaptive golden takes the #7113 ring feed

**What was decided.** `crates/app/tests/golden/pocket_adaptive_v63.cl`
gets the new F words (F800000 -> F795990, scale 0.001 mm/min). No point
moved: the CL text at `92b56d80b` and the old record differ in the F words
only. The test comment names #7113 / PR #7154 as the reason.

**Why.** #7154 (#7113) scales the Offset-rings fallback feed by the
radial chip-thinning factor of the op's optimal load. The migrated op has
load 0.45: sqrt(1 - (1 - 2 * 0.45)^2) = 0.99499, and 800 * 0.99499 =
795.99 mm/min. This is the intended behaviour of the merged fix, so the
golden follows it.

**Considered and dropped.**
- Revert #7154: it is a deliberate, reviewed safety change (slower ring
  feed); the red test only held the old feed.
- Keep the golden and exempt migrated ops from the ring feed: the migrated
  op is a 2D Adaptive like any other, and the test's point record is still
  independent of the migrated params.
