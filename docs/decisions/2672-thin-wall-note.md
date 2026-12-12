## #2672 - The whole-model 2D Contour names the stock between two sweeps and does not clear it

**What was decided.** The operation adds one note when stock over a shoulder
is outside every tool sweep. The note names a point in that stock and Top Z.
The moves do not change.

**Why.** The issue permits a clearing pass or a visible note. A contour walks
outlines. A clearing pass is a pocket or a face job, with its own stepover,
entry and depth rules. It would change the posted path of each stepped part.

**Where the note comes from.** A shoulder is the lower outline of two depth
bands, minus the upper outline grown by the stock to leave and one tool
diameter. The note takes each ring sweep from that shoulder. A strip that is
at most 0.05 mm wide does not count. Inside one tool diameter of the upper
outline, stock is in the sweep of the upper ring, or it is the cusp of a
round tool in an inside corner.

**A corner column counts.** The sweep of a ring is round at a convex corner.
A square lower corner can be outside it, also where the sides are cleared.
A thin column of stock stands there, and the note names it.

**Not limited to thin stock.** A wide ring of stock between two sweeps gets
the same note. A width limit would add a number that no standard gives.

**Not covered.** Two outlines that stand side by side at the same level are
not a shoulder, and they get no note. The contour has no stock outline, so
the note can name stock that the real blank does not have.

**Dropped.** A clearing pass, and a strategy parameter for it.

**Cost to change.** Low. The note is in one module,
`contour_whole_gap.rs`. A later clearing pass can replace it.
