## #7498 - The vertical feed onto a 3D ladder entry's start plane is a plunge

**What was decided.**

- Before a helix, ramp or arc entry that starts from a cut plane with the
  #3671 rapid margin (a pass restart, or a retry from the prior cut plane,
  #6489), the 3D ladder rapids to the plunge height over that plane and
  feeds straight down onto it (`machining3d::descent_retry::rapid_to_descent`).
  That `Plunge` now runs at the plunge feed (`Approach::plunge(op plunge
  feed)`: the link's plunge feed where it states one, else the operation's).
  It ran at `Approach::descent_feed`: the ramp feed, or the cutting feed when
  no ramp feed is set.
- Nothing else moves: the helix, ramp and arc keep the descent feed, and the
  position, kind and order of every move are unchanged.
- The ladder's other vertical feeds already ran at the plunge feed
  (`descent::feed_down`, `level_ctx::plunge_from_top`, the arc lead's drop),
  so this one now matches them.

**Why.** On the built-in "Grbl 3-axis" machine (X/Y 4000 mm/min, Z 1500) a
3D Pocket at the suggested feed (4000) was refused by the machine check on
each of these moves: a pure Z move really asked for 4000 mm/min. On the
issue's repro, 76 of the 1,982 problems on `main` were these moves.

**Stale caches (the #3704 law).** A scoped salt (`operation/stamp_7498.rs`)
moves the stamp of every operation that runs the ladder: 3D Pocket,
Multi-Axis Rough and Rotary Offset. Such a cache reads Stale once. The salt
covers every such op, not only those whose params name a helix, ramp or arc:
the entry can also come from the link transition or from the tool
(`center_cutting`), which the params do not show. Dropped: a bump of
`GENERATOR_OUTPUT_VERSION`, which would make every kind stale for a change to
three (the #6548 and #7117 precedent).

**Plunge feed above the cutting feed.** No rule holds a milling op's plunge
feed under its cutting feed (only the Thread op's plunge is held to its rated
feed, `feed_rating`). An op set that way now feeds these 2 mm at the higher
plunge feed, as its other ladder plunges (which go into the material)
already do. This move ends at the entry's start plane, where the helix,
ramp or arc begins to cut, and the machine check still judges its Z feed
against the Z axis. Dropped:
clamping this one move to `min(plunge, cut)`, which would make it the only
ladder plunge with its own law. (One link elsewhere does clamp: the 3D
Finish boundary pass feeds a descending link at `min(plunge, cut)`,
`finishing3d/boundary_pass.rs`. A rule for every plunge is a maintainer
question, not this fix.)

**Moved files.** Each changes only the F word of these moves, and stamps.

- `crates/motion/tests/golden/kernel_pocket3d_waterline_helix_levels.cl`
  (written again with `WRITE_GOLDEN=1`, `kernel_baseline`): 6 Plunge lines,
  F500 to F100 (the case's plunge feed).
- `examples/catalog/3d/rest` and `3d/rough-finish` (rebuilt with `cargo
  xtask catalog --case`): 64 and 41 `G01` pure Z drops of 2 mm, F1200 to
  F300, in the `.nc` and in the `.camproj` cache; the stamps of the 3D
  Pockets (the salt) and of the ops after them (the program ahead is part
  of their stamp) moved.
- `examples/catalog/multiaxis/wrapped` (Rotary Offset): only its stamp
  moved (the salt); its path and program are unchanged.

**Considered and dropped.** Folding the 2 mm into the rapid: the margin is
there so the tool never arrives at a cut plane at rapid speed (#3671).

**Cost to change later.** Low: one feed word in one helper, one salt.
