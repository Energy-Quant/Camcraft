## #7461 - The thread-wall grant is the cutting edge's on a cutting arc only

**What was decided.** The thread-wall exemption of the solid law
(`thread_bore::excused`, called in `SolidIndex::hits_lo`) now needs
`cut_opening`, the same gate that the slot-opening (#5260) and mouth grants
beside it already had: the flute atoms on a non-rapid arc move. A shank,
a holder, a rapid or a straight feed that stands between the minor and
the major circle of a thread bore is a finding (`ShankHit`, `RapidInPart`,
`Gouge`) and holds the post. The op stamp of each internal Thread op gets
one new salt word (`thread-wall-grant-edge-on-arc-7461`), so a thread path
cached under the old law reads Stale once and is judged again on
regenerate.

**Why.** A thread mill with teeth shorter than the thread runs its shank
on the thread orbit. A shank wider than the gap between the orbit and the
crests stands in the wall. The grant had no condition on the part of the
tool or the kind of move, so it excused that, and only the coarse
shank-against-uncut-stock grid caught the larger overlaps. The thread
generator (`motion/src/machining2d/thread_ride.rs`) cuts an internal
thread only on arcs (helix half-turns, lead-in and lead-out arcs). Its
straight feeds run on the axis, so the gate takes away no grant that a
correct internal thread path needs.

**A scoped salt, not the global one.** Dropped: a bump of the global
verify salt `camcraft-op-stamp-v4` to v5. Tried on this branch, it staled
every saved op of every kind: nine `example_catalog` cases that load their
saved caches, and the literal stamp pins of the laser, waterjet, wire,
deburr, contour and chamfer suites, all for a law that only internal
Thread ops can reach (`thread_op::bores` is the only source of a
`ThreadBore` grant). The scoped word follows the kind-scoped salts already
in `stamp_full` (#4062, #5617, #4649, #5609). It is written in
`stamp_full`, not in the Thread arm of `stamp_with`, so the pinned
pre-#988 pass-control digest stays as it is.

**Cost to change later.** One line each. The wire thread insert of PR
#7300 widens the same `excused()` call for the insert's wall; that grant
is also the cutting edge's on a cutting arc, so it keeps working under
this gate, and its PR merges on top of this one with a conflict only in
the lines that both PRs touch.
