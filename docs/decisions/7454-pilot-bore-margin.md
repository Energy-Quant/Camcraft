## #7454 - The pilot bore check must not loosen with the stock size

**Decided.** A tap or a counterbore pilot credits a drill ahead at the same centre by that drill's open radius, plus 0.10 mm, instead of by the stock grid's cell.

- Same centre means 0.001 mm, the gap the pre-drilled entry already uses.
- The drill must have reached the bore's lowest point. A pointed drill is full width only above `tip + radius * cot` (the 118-degree point when the tool states none). A flat drill is full width at the tip.
- A drill that covers the bore within 0.10 mm overrides a grid that still reads solid. Nothing ahead, and a grid that cannot be read, stay refused: a turned stock is not a coarse cell (#1631).
- A drill that reached the depth and is short of that margin is refused when the grid says open. The grid's own refusal is kept when the grid already refuses, so the existing words stay.
- No drill at that centre: the grid stands, including a hole the raw stock already has.
- A lathe hole stays on the meridian grid. This credit is the mill's XY.

**Why.** The grid reads `radius - cell`, and the cell grows with the stock (`span / 1023`). In 400 mm stock a D2.5 starter was posted under a D3 pilot; in 40 mm stock the same pair was refused. The issue allows a small fixed margin. The facet read already uses 0.05 mm, which is too tight for the tap row the issue keeps: M6 x 1 minor radius is 2.459 mm (ISO 724, 0.5413 x pitch) and a D4.8 tap drill is 2.400 mm, 0.059 mm short. 0.10 mm accepts that pair and a D2.9 starter under a D3 pilot (0.05 mm short, which posts today), and still refuses a D2.5 starter (0.25 mm short) and a D4.4 tap drill (0.26 mm short).

**Dropped.**

- Capping the subtracted cell at 0.05 mm and still trusting the grid. A drill atom clears cells it only overlaps, so a coarse grid stays open past the true radius, and the cap also pushes a true D3-over-D3 read outside the hole.
- Depending on the hole credit of #7441. That credit is not on main. The drills already collected for the turned family carry the radius, the point and the moves.

**Cost to change later.** Low. The margin is one constant in `operation::bore_ahead`. A later credit can replace `drilled_radius` without a change to the cycle.
