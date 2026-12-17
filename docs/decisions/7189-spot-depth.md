## #7189 - The spot cycle keeps its depth law, says so, and honours a stated depth

**What was decided.** A Drill operation with `cycle: "spot"` and no
`bottom_z` keeps the spot law: it cuts `SPOT_DEPTH` (2 mm) below each hole
mouth, or to the hole floor when that is shallower. When that law stops a
spot above its hole's floor, generate now adds a note that starts with
`Spot depth:` and names the depth used, the first hole, its spot Z, its
floor Z and the way to state a depth (`bottom_z`). A stated `bottom_z` is
the spot depth (deeper or shallower than 2 mm), as before, with no note.
`list_operation_types` describes the `cycle` field of `drill`, with the
spot rule. `add_hole_pattern` now writes its stated spot depth as the spot
operation's fixed `bottom_z` (pattern top minus the depth), so a spot deeper
than 2 mm cuts its stated depth instead of being cut short to 2 mm.

**Why.** The spot law is deliberate (`SPOT_DEPTH` in
`crates/motion/src/drilling/hole.rs`, the M8.3 comment in `cycle.rs`, and
kernel tests). A hole's `floor_z` is the hole's geometry: on holes that
`detect_holes` or a hole pick finds, it is the bottom of the full hole, and
a spot drill must not plunge there. The op has no way to tell a typed
`floor_z` from a found one, so `floor_z` cannot be read as "the stated spot
depth". `bottom_z` is the stated depth, and the kernel already honours it.
What was wrong is that the replacement was silent (Prime Directive): the
note and the field description make it visible. The hole-pattern spot depth
is a stated depth that was stored only as `floor_z`, so the 2 mm law cut it
short; storing it as `bottom_z` too makes it honoured.

**Dropped.** (1) A spot cycle that always cuts to `floor_z`: it would make
each spot on detected holes plunge the full hole depth with a spot drill -
a silent change of every existing spot operation. (2) A refusal of a spot
above its floor: the 2 mm dimple is the right toolpath for found holes, so
a refusal would block correct work. (3) A new `spot_depth` field: `bottom_z`
already states it.

**Not reproduced.** The issue also reports that `bottom_z` (7.5 or 9,
`fixed`) and a shallow `floor_z` 8.5 did not change the spot depth. On main
`668c307e3` both are honoured through MCP (the pinning test posts
`bottom_z` 17.25 as Z-2.75, 18.5 as Z-1.5, and a 1.5 mm floor as Z-1.5).

**Cost to change later.** Small: the note is one function
(`drilling::spot_depth_note`); a different default depth changes
`SPOT_DEPTH` and the note's text follows it.
