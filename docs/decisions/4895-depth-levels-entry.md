## #4895 - Each depth level gets its own helix in the cleared column of the level above (Q12)

**Decided.**

- The level ladder (outside the kernel) calls the kernel one time for each
  level, as in K0.
- Each level gets one helix about the same S. The helix of a level starts
  at the floor of the level above plus the clearance, and ends exactly at
  the floor of the level, by the half-turn rule
  (`4895-helix-half-turns.md`).
- The part of the descent above the floor of the level above is in the
  cleared column. Its proof is `InColumn`.
- The step down is the step down of the operation. The kernel does not set
  it.

**Why.**

- Decision 10 asks for an exact helix that ends exactly at the floor. One
  helix for each level keeps that on each level.
- One helix to the full depth would cut a deep hole with a full-width
  bottom on the levels below the first. That breaks the load limit
  (decision 8).
- The step down is an operation field today. The kernel does not own it.

**Dropped.**

- One helix to the full depth at the start.
- A ramp on the lower levels: the helix is the entry of the controls.

**Cost to change later.** Medium. The level ladder and the entry stage
both read this rule.
