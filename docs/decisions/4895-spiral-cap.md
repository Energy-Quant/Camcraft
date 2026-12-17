## #4895 - The cap of a confined spiral is 2.5 times the tool diameter (Q10)

**Decided.** The cap of the opening spiral of the fronts strategy is a
recipe parameter. Its default is 2.5 x the tool diameter. For the D8 tool
of the controls it is 20, the value of control 4. A morphing spiral that
covers the whole region alone (the spiral strategy) has no cap.

**Why.**

- Control 4 uses 20 with a D8 tool.
- The opening must give room for the first hairpin: the turn-back
  diameter (5 for the controls) plus the step and the tool. A size that
  follows the tool keeps that room for other tools.
- A recipe parameter lets an operation change it with no stage change.

**Dropped.**

- A fixed 20 mm: too large for a small tool in a small pocket, too small
  for a large tool.
- A cap from the region (for example the largest inscribed circle): it
  changes the opening with each shape, and no control shows it.

**Cost to change later.** Low. One default in the recipe.
