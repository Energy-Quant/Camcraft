## #5635 - Multi-Axis Deburr: a ride that no pose reaches names the pose, not the exposure

**What was decided.**

- When Multi-Axis Deburr keeps edges and the pose search reaches none of
  them, the refusal is the new text of `multiaxis::deburr_unreached`:
  `multi-axis deburr: no pose reaches the picked edges - N edge segments are
  exposed and have no clear pose (A outside the max tilt of T deg, the
  rotary plane or the cone's flank, first near (x, y, z); B blocked by the
  shank or holder, cone, bottom window or entry/exit sweep, first near
  (x, y, z)); ...`. Before, a ride with a manual pick answered with the edge
  filter's text ("the picked edges hold no exposed edge"), which was not
  true of an edge that the filter kept.
- The pose cause comes before the filter cause. If one or more segments
  got to the pose search, the edges were exposed and kept, so the filter
  text does not apply. The filter text stays for a ride where no segment
  got to the pose search (a pick on no rim or crease, or filters that
  removed each edge).
- The same rule applies to a ride without picks. Its old text ("found no
  edge it can break ... (N edge segments have no clear pose)") also said
  "no edge" for edges that were found.
- The refusal of the `Refuse` policy keeps its words and gets the place of
  the first segment of each cause (`first near (x, y, z)`).
- The kind of the error does not change: `GenError::Empty` for a ride that
  cut nothing, `GenError::Invalid` for the `Refuse` policy.
- The tally and the two texts are in a new module,
  `crates/motion/src/multiaxis/deburr_unreached.rs`. `deburr_axis.rs` is at
  the 400-line limit and must not grow.

**Why.** The report of #5635 shows one message for two causes. The pinning
tests show the same on `main`: a picked 90-degree crease under a flange,
with a holder that cannot pass the flange, was refused as "no exposed edge"
at max tilt 30 and 85. The same pick cuts when the flange is absent, and it
cuts under a 3 mm overhang when a tilt can leave. Thus the edge filter and
the edge scan do not drop an edge that is hidden from +Z. There is no
exposure test to repair. The only defect is the text.

**No check changed.** The pose search (`deburr_pose`), the clearance test
(`deburr_clear`) and the counts are the same. A ride that was refused is
still refused. A ride that cut gives the same path and the same notes.

**Considered and dropped.**

- Name the band that blocks (cone, shank, holder, bottom window or sweep).
  `deburr_clear::clear` returns one verdict for all bands. A cause for each
  band needs a change of the clearance code, which is collision-check code.
  That is more than this issue needs. The text gives the count of each of
  the two causes and the place of the first segment of each.
- Change `EdgeFilter::empty` to know about the pose search. The 3D Deburr
  uses the same function with its own counters. The caller knows the pose
  tally, so the caller decides the order.
- Put the wedge-size and degenerate-face counts into the new text. A pick
  whose edges are all outside the range of the break size still gets the
  filter text. This case was not reproduced here and is not changed.

**Cost to change later.** The texts are in one module with five pinning
tests (`multiaxis::deburr_axis_tests::unreached`). A cause for each band
would add a diagnostic return to `deburr_clear::clear` and one more field
to the tally.
