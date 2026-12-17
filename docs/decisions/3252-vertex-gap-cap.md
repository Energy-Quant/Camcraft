## #3252 - A STEP heal never widens the vertex gap, and a kept gap is named

**Decided (unattended; the maintainer decides at review).** This PR was
taken over from @dlewis1000 on the maintainer's word and refreshed over
#5125 (#5119), which already makes the vertex gap limit follow the tolerance
that the file states (`VertexGapLimit`: the stated tolerance, clamped to
0.001..0.01 mm). The limit itself is not changed here.

- **A heal never widens the gap.** When the converter's healer removes edges
  of a STEP solid, the healed body is kept only if its largest vertex gap is
  not larger than that of the file's own edges (`build_record`, by more than
  `HEAL_WIDENING_MM`, 1e-6 mm). If the heal widened it, the healed body is
  dropped and the file's own edges are judged as in the over-limit case of
  #3259: they must meet the limit and the full validity check, or the solid
  is refused by name, with the edge counts and the maximum gap before and
  after healing. The refusal starts with the widening it saw ("The healing
  removed N edge(s) and widened the maximum vertex gap from A mm to B mm").
- When the file's own edges cannot be built to compare (an edge without a
  3D curve, a converter error), the healed body, which met the limit and
  its checks, is kept with a note that says so. It is not silent.
- Kept from the original branch: the vertex gap is counted apart from the
  edge gap (`EdgeGap::vertex_mm`); a kept vertex gap over the chord makes
  `camcraft_geometry::step` mesh at the file's looser tolerance from the
  start and hand the model out as reduced fidelity (#864), or refuse by
  name; a solid that keeps a gap over 0.001 mm gets a note with the limit
  that passed it.

**Why.** The owner's real Fusion part (7 Dec 2026, on #3252): healing removed
2 edges and the maximum gap grew from 7.7e-3 mm to 1.9e-2 mm. That case is
already refused on main, because the healed gap is over the limit. The same
fault inside the limit was kept: the healer could move a vertex farther off
its edges and the import still passed. A model must not get worse than the
file by a repair. The measured vertex gap is a real reading, not an estimate
like the edge-gap figure, so it may loosen the mesh before the fine pass
(the one exception to #4632's first pass at the chord cap).

**Dropped.**
- Twice the stated tolerance as the limit (this branch's
  `EdgeGapCap::vertex_limit_mm`): #5125 chose the stated tolerance itself;
  the limit stays as merged. Whether a model 2.3 times over its own stated
  tolerance should read with a visible note is an open question for the
  maintainer (`ASK:` in the PR body).
- Keep the healed body whenever it meets the limit (main before this PR): a
  repair that widens the gap passed silently.
- Refuse when the source cannot be built to compare: it would refuse healed
  bodies that met every check, only because the comparison is missing.

**Test changes.** `still_accept_a_healed_box_whose_gap_meets_the_limit`
followed the old rule; see the PR body for its new reading. The repro is
`a_heal_that_widens_the_vertex_gap_is_not_kept`.

**Readings after the refresh of 15 Dec 2026.** Main moved solidcore to
3e0426aa (#6304) after this rule was measured, and two fixtures changed
their side of the validity check. In the failing cases the check judges a
vertex at a quarter of the stated tolerance. The rule did not change.

| Stated | Source gap | Healed gap | Result |
|---|---|---|---|
| 0.001 mm | 3.0e-4 to 5.5e-4 mm | 7.6e-4 to 8.9e-4 mm | refused by name: the source fails the check at 2.5e-4 mm |
| 0.001 mm | 6.0e-4 to 9.0e-4 mm | 9.2e-4 to 1.1e-3 mm | the file's own edges are kept, with a note |
| 0.005 mm | 1.3e-3 mm | 2.0e-3 mm | refused by name: the source fails the check at 1.25e-3 mm |
| 0.01 mm | 1.3e-3 mm | 2.0e-3 mm | the file's own edges are kept, with a note |

The first row is the cost of the rule: main reads that file with the healed
body, whose gap is inside the limit. This PR refuses it. The result is not
monotonic in the gap, because solidcore sets the tolerance, not CamCraft.

**Cost to change.** The rule is one branch in `build_record` and the
constant `HEAL_WIDENING_MM`.
