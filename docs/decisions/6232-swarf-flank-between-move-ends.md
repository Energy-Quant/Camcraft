## #6232 - Swarf proves the flank for the whole move, not only at its ends

**Decided.**

1. A new guard, `stamp_between::guard_between`, runs on the finished
   swarf path (both swarf kinds), after the link law and the turn guard.
   It proves every posed cutting move (each kind except rapid) whose pose
   leans at either end: the flute column stays at least `r - tol` from
   every facet for the whole move. The first move that is not proved
   refuses the path by name ("swarf flank between its move ends at move
   N ..."), with the path as the refusal's ghost.
2. The motion model between two move ends: the tip runs the straight
   line between the two stated tips, and the axis turns on the great
   circle between the two stated poses at a uniform rate (slerp), over
   the same time. Its midpoint pose is the normalized mean of the two
   end poses, the model of the #6052 review probe.
3. The proof is exact up to a stated slack, not sampled. The swept
   column is cut into cells (column length x move time). Each cell is
   read as the two triangles of its bilinear patch, with the exact
   triangle-triangle distance of `stamp_sweep`. The true sweep stands
   within `e = (r + s1) th^2 / 8 + (s1 - s0) |a(t1) - a(t0)| / 4` of
   the triangles (slerp chord error plus a quarter of the patch twist).
   A cell is proved when `gap - e` holds the floor, in the part when
   `gap + e` does not, and halved along its longer extent otherwise.
4. The proof slack is 0.1 micron (`SLACK = 1e-4` mm), under the
   project's micron lattice, so that a pose proved at the floor exactly
   does not spend the budget on its own tangency. A move that needs more
   than 16384 cells, a non-finite input or two axes a half turn apart is
   not proved, and the guard fails closed (refuses).
5. The column runs from the ball centre until it leaves the facets' box
   grown by the floor, the convention of `flank_clear` (#6021).
6. The pinning test (`swarf_between_ends`) reads the review probe's
   blade (twist 170 deg) at R2 / tol 0.05 and R3 / tol 0.01. Each case
   posts with every read between move ends in the tolerance, or refuses
   with the between-ends text, and then the path it refused (the ghost)
   must read more than 0.05 mm past the tolerance. Both cases refuse
   today; the refused paths read 0.322 mm and 2.073 mm past.
7. Tests that read laws of the posted swarf path (`ruling.rs` on the
   open tube, `swarf_ruled_flank.rs` on the 150 deg blade) now read the
   same laws on the path from the refusal's ghost when the guard refuses
   (`posted_or_refused`). Any other refusal still fails them.

8. An arc that holds a lean at either end is never proved: the guard
   refuses it by name (review of PR #6270). The sweep proof reads a
   straight tip line, and an arc is not its chord: a shelf over the arc
   stands clear of the chord's sweep. The stamp keeps an arc only for an
   upright pose, so such an arc is a ring feed that follows a leaning
   cut with no rapid between (the pose turns back during the arc). No
   path that posted before refuses for it: the capped blade, the tube
   without rings and `multiaxis/five-axis` post as before. An arc under an upright pose at both ends is not read, as
   before; it is the base plan's own move.
9. The base-note pin of swarf (`base_notes.rs`, #6181) reads the same
   open tube with the waterline rings off. With the rings on the guard
   refuses that tube (item 7), and a refusal carries no notes. With the
   rings off the tube posts, and the base plan gives two notes (the
   raster's refused ground samples, and the steep flanks left uncut).
   The pin now also requires both notes on the base plan.
10. The scoped stamp salt of the swarf kinds moves again
    (`stamp_swarf.rs`): a cache saved under #6021's salt can hold a move
    that the guard now refuses, so it reads Stale once. The old salt
    stays in the list for the test that reads each salt era. The
    `multiaxis/five-axis` case was rebuilt: only its Swarf stamp line
    moved, the cache and the NC are byte-identical.
11. The helper `posted_or_refused` has one copy
    (`tests/multiaxis/swarf_refused.rs`). `pivot5d.rs` reads it by path
    from `tests/pivot5d/swarf_tube.rs`, where the tube's pivot test now
    is, so `pivot5d.rs` is shorter than on main and no test binary is
    new.
12. The error of one cell is its own function (`cell_error`), with a
    unit test that measures the bulge of a slerp off its chord against
    it. The test is red when the slerp term is dropped. A test at the
    level of the verdict was not found: the union of the cells still
    covers the true sweep to a higher order when the term is dropped
    (the bulge of one cell falls into the next cell along the column),
    so the term makes each cell's bound hold on its own, and no fixture
    we built changes its verdict without it.

**Why.** The stamp proves each pose at its station only. On the 170 deg
blade a feed that turned 24.3 deg stood its flank 0.372 mm in the part
at t = 0.36 (the issue's 0.305 mm was the midpoint). The guard also
found more moves that stand in the part between proved ends, on the
fixtures that posted before:

- the 150 deg blade (#6021's test): plunges from the clearance onto the
  twisted flank under a lying pose, up to 2.5 mm in;
- the open tube of `ruling.rs`: link re-entry plunges at the rims, up to
  2.95 mm in (the column crosses the tube wall), and feeds near the rims
  that turn 2.5 deg, 1 to 4 microns past the tolerance.

These are silent gouges today. The Prime Directive puts a refusal before
a subtly wrong path, so these fixtures now refuse by name.

**Considered and dropped.**

- Halve a station that is not proved at its plan ball midpoint, pose
  the new station by the pose law, and pose the whole path again (up to
  4 halvings). Built and measured: it does not converge on the 170 deg
  blade, because the pose law jumps there (one half takes the whole
  24 deg turn), and it judged cut turns past 30 deg that the link law
  replaces later. Dropped for the guard alone.
- Sampled reads of the column at a few times in each move: a facet edge
  can stand between two samples, the same defect #6021 closed for the
  column itself.
- Guard the rapids too. The guard found rapids under a lying pose that
  cross the part between their ends (summed over the seven swarf tests
  of the motion suite: 157 rapids, and 168 link swings with a turn past
  30 deg that are not proved). A rapid is not
  bounded by the plan's tolerance, and many controls do not move G0 on
  a straight line, so the tip-linear model is not the rapid's model.
  Filed as #6264 (P1) instead.
- Prove a leaning arc by its chords (`Move::segments3`), with the
  sagitta added to the error. The proof needs a model of how a control
  turns the axis during G2/G3, and we have no public source that states
  one (the model of item 2 is for a line). A refusal is correct under
  each model. No shipped path needs the proof today (item 8).
- Make the link and plunge laws prove their sweep so that the tube and
  the twisted blades post again. That is new link-law design, larger
  than this issue. Filed as #6265 (P3).
