## #4895 - The four controls give the entry point S as a user pick

**Decided.** Each control law test gives S as a user pick: X0 Y0
(control 1), X0 Y28 (control 2 and control 3, `4895-control3-setup.md`),
the point of control 4 (X29.1395 Y-11.8237). The seed check (inside the
region, helix room) runs on each pick.

The rule that computes S when the user picks none (Q9) is not part of
this design. It is its own issue, filed with build step a2 (the seed and
the pick check). Until that issue lands, the seed function refuses an
operation with no pick only if no point passes the check; else it takes
the point of the region with the largest clearance (the centre of the
largest inscribed circle of the clearing region), and the status line
names it as the computed entry.

**Why.**

- Decision 6 of #4895 makes the pick allowed and checked. The controls then
  test the pick path.
- The issue gives S for the controls, but not the rule that finds S. A
  test that depends on an unknown rule fails for the wrong reason.
- Decision 9: a different strategy or a broken constraint fails. A
  different S is neither; it only moves the readings.

**Dropped.**

- Invent a seed rule that gives X0 Y28 and -30 deg: there is no source for
  it.
- Test the controls without S: the readings then depend on the seed rule.
- Hold the seed function until the rule is designed (Q9): then the kernel
  cannot plan an operation with no pick.

**Cost to change later.** Low. When the seed rule exists, one more test
runs each control without the pick.
