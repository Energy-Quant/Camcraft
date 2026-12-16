## #7309 - Two chamfer rings that touch from inside are a touch: the test follows the joint rule of #7035

**Decided.** The verifier does not change. The app test
`internal_circle_axis_and_non_sampled_angle_touches_record_each_stage` now
expects a clean post for the R2 circle that touches the R4 circle at X4 Y0.
The same test gets an R1.5 circle that touches at the same point. Its post is
still held by `Crossing`, so the test still proves that the finding blocks a
post. The row of this test in the touch table of `RECOMMENDED.md` ("normal post
is held by `Crossing`") is replaced by this entry.

**Why.** The pair is a touch, from the geometry and not from the verdict:
- The planned rides are arcs of radius 4 about (-0.000001, 0) and of radius 2
  about (2, 0). The inner arc stands out of the outer arc by less than
  2e-6 mm. That is the rounding of the posting grid (1e-6 mm).
- The old `Crossing` came from the chords of the two arcs at the 0.01 mm
  tolerance. Two chord joints stand less than 1 um apart beside the touch
  point, and the chords cross there. The joint rule of #7035 (#7064) reads the
  two joints as one vertex, and the walks do not pass through each other.
- The straight-wall touches of the same file already post clean.

**The safety check.** The inner ring was moved through the outer ring, with 3600
pairs of chord phases for each overlap. The table compares the exact law with
the verifier.

| Overlap (mm) | Exact law reports | Hidden by the joint rule |
|---|---|---|
| 0 (touch) | 3526 | 1 |
| 0.0001 | 3543 | 2 |
| 0.0005 | 3580 | 5 |
| 0.001 | 3598 | 7 |
| 0.0015 | 3600 | 2 |
| 0.002 and more (to 0.05) | 3600 | 0 |

"Hidden" means that the exact law reports a pair and the verifier reports none.
A ring that breaks through crosses the other one at two points, and one
reported pair holds the post. Thus this sweep measures the outcome for the ring
pair. The rule at one joint is pinned by `crossing_joint.rs` (#7035).
An overlap of two reaches (0.002 mm) or more is never hidden in this sweep.
The rule can excuse a ring overlap of 0.0015 mm, which is more than the 1 um
joint distance that #7035 names, and is below the 0.01 mm gouge tolerance.
`crates/sim/tests/gouge_laws/crossing_tangent_rings.rs` pins the recorded pair
and the limit of two reaches.

**Dropped.**
- Revert #7064. It brings back the false hold of #7035 and does not make this
  pair safer.
- Keep the joint rule away from arcs. The reading would then depend on how the
  path is written, and the same touch in straight chords would still post.
- Make each tangent circle pair post. Most pairs (R1.5 is one) are still held,
  because their joints are more than 1 um apart. That is the stricter reading.
  A change there loosens the law and needs its own issue.

**Cost to change.** One expected value in the app test and one sim test module.
