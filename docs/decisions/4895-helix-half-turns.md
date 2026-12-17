## #4895 - The helix has whole half-turns; its start height follows from them

**Decided.**

- pitch `p = pi * D_h * tan(a)`, with the typed angle a.
- half-turns `n = ceil((Z_top + clearance - Z_floor) / (p / 2))`.
- start Z = `Z_floor + n * p / 2`. The helix ends exactly at the floor.
- The angle is never rounded. The start is between the clearance and the
  clearance plus a half pitch above the stock.
- "The last half-turn becomes shorter" (decision 10, Q8): the flat circle
  of radius r0 on the floor follows the helix. Its last half-turn is cut
  short at the angle where the spiral (or the first front) starts, so that
  the spiral starts from it with a tangent. The helix itself keeps whole
  half-turns.

**Why.**

- Decision 10 of #4895: the angle is exact, the helix starts just above the
  stock and ends exactly at the floor.
- The rule gives the numbers of the controls exactly: D6 at 3.0 deg gives
  p = 0.9879; for depth 4 and clearance 0.3, n = 9 (4.5 revolutions) and
  the start is Z+0.4454.

**Dropped.**

- Start at exactly the clearance and end with a part turn: it gives Z+0.3,
  not the Z+0.4454 of the controls.
- Fit the angle to whole turns: decision 10 forbids a rounded angle.
- Read "the last half-turn becomes shorter" as a short last half-turn of
  the helix (Q8): with the start at Z+0.4454 the helix already ends at the
  floor on a whole half-turn, so a shorter helix half-turn cannot happen
  in the controls. The only part that can be shorter is the flat circle.

**Cost to change later.** Low. One formula in the entry stage.
