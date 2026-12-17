## #4895 - One fallback chain: spiral, fronts, rings, rows

**Decided.**

- The four base strategies form one chain in this order: morphing spiral,
  edge-walking fronts, offset rings, zigzag rows.
- The planner starts at the default strategy of the operation. It tries
  only the strategies after it in the chain.
- Each failed try gives one `Fallback` record with a named reason. The app
  shows each record as one status line note (K0 law L4).
- The next strategy must meet each law, the load limit included. The
  100 % engagement slot is a refusal (`FULL_WIDTH_SLOT`), never a
  fallback.
- After the last strategy, the plan is refused (`NO_STRATEGY_COVERS`), with
  each strategy tried and its reason.
- A strategy that the user picked does not fall back. It is refused, and
  the fix text names the next strategy (Q15).

**Why.**

- Decision 7 of #4895: try the next strategy and say so; never a worse
  path with a warning only.
- The order goes from the strongest shape condition to the weakest. The
  spiral needs a region that S sees whole. The fronts need only a path from
  S and room for a hairpin. Rings need a legal opening. Rows need only a
  legal entry.
- The order also goes from the fewest links to the most: one spiral, then
  branches, then rings, then rows.
- A user pick is an explicit order. K0 obeys an explicit user choice or
  refuses it (for example `Links::Retract`). A silent change of an
  explicit choice is the failure that decision 7 forbids.

**Dropped.**

- A chain for each operation: more to test, and no case in the controls
  needs it.
- A fallback to a strategy before the default (for example rows to
  spiral): it can change the shape that the user asked for in a large way.
- A fallback for a user pick: see Q15.

**Cost to change later.** Medium. The chain is one list in the recipe
layer. A change moves the readings of the law L4 fixtures.
