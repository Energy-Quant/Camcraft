## #5608 - 2D Pocket Auto starts at an outer loop that lies in open air

**What was decided.**

- The 2D Pocket arm of the generator gives the ring planner the judged
  stock footprint when `pass_start` is Auto (the same footprint the 2D
  Offset reads, `pass_start_stock::footprint`). A side that the user
  chose (Inside, Outside) is passed as before, with no footprint.
- `ring_side::resolve` has one new case for a pocket (Auto, not round a
  part, footprint known): when the strategy is a ring strategy
  (Waterline, Offset rings), the cutter-centre area has an island, and
  each outer edge of that area stands off the stock wall all round (the
  same `on_wall` test that #3744 uses round a part), Auto is Outside,
  with the footprint kept. In each other case the pocket keeps the
  core-first Auto with no footprint, byte for byte as before.
- This replaces a part of the #3354 decision ("with Auto,
  `pocket_started` is that function byte for byte"): on the fig8 2D
  Pocket with Outside containment the area runs past the stock, so Auto
  now cuts each level from the stock edge in. The pin
  `fig8_pocket_auto_keeps_the_core_first_order` became
  `fig8_pocket_auto_starts_at_an_outer_loop_in_open_air`, and the golden
  `kernel_pocket2d_fig8_waterline_auto.cl` was written again.

**Why.** On a level that cuts through the stock, the core-first order
cuts the rings next to the island through first. The skin between them
and the stock edge is then joined to nothing and comes loose (the report:
a strip 6.5 x 97 mm, with no warning). Outside keeps the skin joined to
the part until the last ring. Prime Directive: a silent unsafe path is
the worst failure.

**Considered and dropped.**

- Give the pocket `around_part` = true: `resolve` then picks Inside for
  each pocket whose outer edge is on stock, which changes every pocket
  golden and adds full-width wall cuts to ordinary pockets.
- Resolve to Outside without the footprint (the same input as a user's
  Outside): each start ring then reads as a wall, and the path says
  "the outer edge of this area is a wall in the stock", which is false
  here.
- A pocket with no island: nothing is freed between rings and an island,
  so it keeps the core-first Auto.

**The Auto golden on two platforms (#5356).** The first rewrite of
`kernel_pocket2d_fig8_waterline_auto.cl` was made on macOS arm64, and
x86_64 Linux gave 6300 moves in place of 6318. On each platform the new
Auto output is the Outside output with the Auto notes. The difference
between the platforms is the open #5356: one-ULP libm differences in the
tessellation of the fig8 waist cylinders put other Feed vertices on the
same straight waist chords (within 1 µm of them). The start points, the
ring order and the levels are the same. Thus Auto now shares the #5356
cases (Waterline Outside, Offset rings Outside, Zigzag).

- Decided: each of these four cases keeps one byte-exact golden for each
  measured platform: `kernel_pocket2d_fig8_<case>.cl` (x86_64, written on
  Linux) and `kernel_pocket2d_fig8_<case>.macos-arm64.cl`. The test picks
  the file by `cfg!` (the `pocket3d_hsm.rs` per-platform pins are the
  precedent). A new fast pin, `golden_arch`, reads both files of each case
  on every platform and proves that they hold the same toolpath: the same
  notes, the same warning kinds, the same non-Feed moves, and Feed runs
  with the same ends whose vertices follow, in order, the other run's
  feeds within 1.5 µm. A moved vertex, feed, plunge or note fails it.
- Dropped: a tolerance in `write_golden` (#5309 dropped it too: it masks
  real changes); a golden made on x86_64 only (the heavy step stays red on
  arm64); the #5356 fix in `crates/geometry` (it changes `kernel_laws_fig8`
  and sibling goldens, and it is the scope of #5356, which stays open:
  the generator is still not identical across platforms).

**Cost to change later.** Low: one branch in `ring_side::resolve_pocket`
and one `StartSide` in the 2D Pocket arm of `generate.rs`. The avoid and
rest pocket arms still take Auto as core-first (not in this change).

**Review fix: stock on the closing edge.** Review 6207278133 found that
the stock test sampled adjacent points but omitted the implicit closing
edge of a `Loop`. A loop could then read as open air when only its closing
edge stood in stock. This affects the shared test used by pockets and
operations round a part.

- Decided: close each `Loop` explicitly before the existing stock test.
  This checks the last-to-first edge as well as the other edges. Keep the
  open walks used by `level_order::order` unchanged. Add pins for each
  stock-facing edge, rotated loop inputs, both ring strategies, and the
  open-air case.
- Decided: put the pocket `StartSide` construction in `pass_start_stock`,
  beside the existing helper that reads the stock and operation parameters.
  This removes the added construction from the oversized `generate.rs`.
- Why: the stock classification must include the whole loop. Its result
  must not depend on which edge is stored as the closing edge.
- Dropped: close every sampled walk. Some `Piece` walks are open, so that
  change would test an edge that the walk does not contain. A new sampling
  algorithm is also outside this fix.
- Cost to change later: low. Closure stays at the `Loop` caller, and the
  stock footprint keeps its existing document boundary. No dependency is
  added. The avoid and rest pocket paths keep their existing behavior.

**Review fix: breaking class.** Pre-checks 6208989509 and 6209426465
found that the PR changes the golden
`kernel_pocket2d_fig8_waterline_auto.cl` (Auto ring order and start
point), but that no commit marks the change as breaking.

- Decided: the PR is breaking (review law **The class follows the
  diff**: a changed golden `.cl` is breaking unless a review says why
  not, and in doubt the higher class). A forward commit with a
  `BREAKING CHANGE:` footer records it. The branch history is kept: no
  rebase, no force-push.
- Why: the Auto output of a 2D Pocket with an island changes for
  existing projects. A user who posts the same project again gets a
  different toolpath. The cut must count this change for its version.
- Dropped: a review statement that the change is not breaking. The
  change is deliberate and visible in the NC output, so that statement
  would be false.
- Cost to change later: none. The footer only sets the release class.
