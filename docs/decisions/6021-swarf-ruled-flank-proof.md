## #6021 - Swarf ruled pose gets a flank proof; the flank proof is dense

**Decided.**

1. The ruled branch of the swarf pose law (`stamp_pose::pose_law`) states
   the projected ruling only when its flute column is proved in air
   (`flank_clear`). An unproved ruling pose falls through to the lean law
   and its existing proven ladder (`swarf_fallback`: the lean, then the
   ruling toward the air side, then the other end; then the hold of the
   pose coming in), which refuses the path by name where no pose clears.
2. `flank_clear` proves every point of the column, not only its samples
   (new module `stamp_flank`). For two samples a span L apart that both
   stand at least `f` from the mesh, every point between them stands at
   least `sqrt(f^2 - L^2/4)`. Spans whose bound falls short of the floor
   `r - tol` are halved until proved, a sample is in, or a budget of 8192
   distance reads is spent; a spent budget fails closed (not proved). The
   ball centre is now a sample too.
3. The proof reads the distance to the NEAREST facet (`nearest_capped`),
   not the first-hit read `nearest_within`, which stops at any facet
   under its cap and so can overstate the air. With the first-hit read
   one cut on the pinning blade stood 0.051 mm in at 0.05 mm.

**Why.** The ruled pose was taken as "surface truth", which holds only if
the direction is a ruling of a developable flank; the field analysis
accepts a region with 5 percent ruled area, so a twisted blade got ruled
poses with the flank up to 0.076 mm in the mesh at a 0.05 mm tolerance.
The half-radius sampling of the old proof let a point between two clear
samples stand up to 0.095 mm deeper for a 3 mm radius.

**Considered and dropped.**

- A fixed finer step chosen from the sagitta (samples tested against a
  raised floor): it tightens every pose's floor by a share of the
  tolerance and costs a fixed number of reads on every column; the
  adaptive halving keeps the floor exactly `r - tol` and spends reads
  only near the mesh.
- Tightening `ruling::analyze` (the 5 percent rule): it changes which
  regions are swarf-cut at all, a wider change than the missing proof.
- A shank escape for the ruled case: the ladder that exists is enough to
  either state a proved pose or refuse.

**Cost to change later.** Small: the proof is one function behind
`flank_clear`; the ruled-branch check is one condition. A twisted-ruling
proof (draft #6023) can share or replace `stamp_flank::column_proved`.

## #6021 - Review follow-up: fail closed on NaN and bad axes; salt the swarf stamp

**Decided.**

1. `column_proved` checks each sample of a span on its own (finite and at
   least the floor) before it takes their minimum: `fa.min(NaN)` is `fa`,
   so the old `min` then `is_nan` check passed a one-sided NaN read.
2. `column_proved` and `flank_clear` fail closed unless the axis is finite
   and unit length (`stamp_flank::unit_axis`, |a|^2 within 1e-6 of 1).
3. `pose_law` returns a `level_ruling` pose directly: `level_ruling`
   already proved its flank, so the second `flank_clear` call was the
   same proof twice. Output is unchanged.
4. A scoped stamp salt for `Swarf` and `AdvancedSwarf` only
   (`operation/stamp_swarf.rs`, the #5681 / #5766 pattern): a cache saved
   before this change can hold a ruled flank in a twisted blade, so it
   reads Stale once and the post refuses it until regenerated.
5. The wall test moved from `multiaxis/stamp_tests.rs` to the test module
   of `stamp_flank.rs`, so that file stays at its `main` size.

**Why.** Prime Directive (a NaN read or a garbage axis must never prove
air) and #3704 (a change of generator output that fixes a defect makes
old caches stale).

**Considered and dropped.**

- Bumping `GENERATOR_OUTPUT_VERSION`: it would make every kind's cache
  read Stale, not only the swarf kinds.
- Writing the salt and its test seam inline in `operation/stamp.rs`: that
  file is already past 400 lines; the new module keeps its growth to a
  few lines.
- Keeping those few lines in `operation/stamp.rs` (review of 2026-12-09):
  the file must not grow at all. The traverse-law salts of `stamp_full`
  (#2965 to #3100, with the new #6021 salt in its place) moved to
  `stamp_traverse.rs` with the byte order of the hash unchanged, so
  `stamp.rs` ends shorter than on `main`. Dropped: a move of other salts,
  which would split the one ordered list in two places.

**Cost to change later.** Small: one predicate and one salt string.
