## #5638 - Multi-Axis Deburr declares the cone's run-out past a piece end

**What was decided.** Where a Multi-Axis Deburr piece stops inside a picked
edge segment (the next stretch was skipped), the declared break
(`EdgeBreak` with a framed `EdgeBreakVolume`) gets one more segment at that
end. The segment lies on the end's own mesh segment, uses the end's own
frame (outward normal and across direction), and is no longer than an upper
bound of how far the cone reaches past the end inside the declared cap. It
also stops at the end of the mesh segment. Where the longer record is not
sane, the plain record stands. The change is in the motion crate only
(`multiaxis/deburr_runout.rs`); the break record, the stock verdict and the
project file do not change.

**Why.** The cone is round at the end of a piece. It cuts the requested
chamfer wedge a short way past the last kept point (the clearance law,
`deburr_clear::in_break`, already excuses exactly that wedge along the
whole mesh segment). The record ended with a flat plane at the kept point,
so the stock verdict read the run-out as a gouge and blocked the post.

The bound. In the chamfer plane's frame (tip on the plane, generatrix `g`,
outward normal `n`, half-angle `h`), a point lies in the infinite cone only
if `zeta^2 <= 2 xi eta tan h + eta^2 (tan^2 h - 1)`. Each cap point at
`lambda` past the end has `xi` and `zeta` linear in `lambda` (for a lean `l`
along the travel). Bounding the other terms over the cap
(`|sigma| <= chord/2`, `0 <= eta <= depth`) gives one quadratic in `lambda`;
its larger root bounds every cut. The infinite cone contains the cone, its
sweeps along its own axis (entry and exit) and the shank above it. Earlier
passes have a smaller setback, thus a shallower plane, and the final
setback's bound covers them. For the 6 mm, 90-degree cone of the report
(width 1.4142) the bound is about 2.0 mm.

**Safety.** The credit only grows inside the requested wedge of the same
picked mesh segment, and only up to the bound. What the bound adds beyond
the real cut is material that the operation was asked to break: the verdict
reads it as permitted rest, never as a demand. A cut below the chamfer
plane, a cut of a different face, and a cut past the mesh segment keep their
gouge verdict.

**Considered and dropped.**

- *Put the end cone into the break record* (`EdgeBreakVolume` with end
  cones, credited by an exact column/cone intersection). Exact, but it
  changes a public record that other crates build, the stock verdict reads
  and the project file stores (`break_dto.rs`).
  Too wide for a P3 fix; the bound is close (the pin
  `the_reach_bounds_every_cone_point_in_the_cap_and_is_near_tight_without_lean`
  checks it is within 10 percent with no lean).
- *Declare the whole skipped part of the edge.* Simpler, but it credits
  material that no cut touched, far from the end.
- *Use the ball of the slant length around the tip as the bound.* Proven but
  about twice the reach; it credits more of the uncut wedge than needed.
- *Extend along the next collinear mesh segment too.* A run-out across a
  mesh vertex is not declared. The case is rare (a piece ends at a stretch
  end, and stretches divide one mesh segment), and a missing credit gives a
  visible false gouge, not a hidden one. Follow-up if a report shows it.

**Cost to change later.** Local: `deburr_runout.rs` and the call in
`deburr_axis::declared`. An exact end-cone credit can replace the bound
without a change of the verdict's callers.

**Saved projects (review audit of 57e604359).** The breaks are cached
output: the project file stores them, and a cache saved before this PR
keeps the false gouge and reads Fresh. The fix moves the scoped Multi-Axis
Deburr salt of #5636 (`stamp.rs`, `DEBURR_SALT`, now
`multiaxis-deburr-runout-5638`). A Multi-Axis Deburr cache of the #5636 era
or older reads Stale once and clears on regenerate; no other operation's
stamp moves. The test seam takes the salt of each older era, and
`stamp_5636_tests.rs` pins both eras (red with the #5636 salt put back).

- *Bump `GENERATOR_OUTPUT_VERSION` to 7* (the audit's first option). Dropped:
  it makes the cache of every operation kind stale for a change of one kind.
  The scoped salt is the #5636 / #6190 pattern for exactly this case.
- *A new salt beside the #5636 salt.* Dropped: it grows `stamp.rs` (over 400
  lines) by a block; moving the one salt adds one line.
