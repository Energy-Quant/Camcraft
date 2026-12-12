## #4861 - user guide batch 2 (#4435 to #4471)

**Decided.** Batch 2 covers the eight items #4435, #4443, #4463, #4466,
#4468, #4469, #4470 and #4471. Six get guide text. #4468 (the Klartext
reader) and #4470 (`app::nc_sim`) get no guide text: on main
`21ad8f02b` neither has a user path. `parse_klartext` has no caller outside
`crates/gcode`, and `camcraft-sim --dialect` has no Klartext entry.
`nc_sim` is called only by tests: no menu, MCP tool or CLI command
reaches it. Text for a feature that a user cannot reach would mislead.

The 3040 router (FluidNC) goes in the Mill section of `machines.md`, not
in the Router section: its file declares `kind: "mill"`, and the Router
section says that a router file declares `router`.

**Why.** The guide describes what a user can do. Each fact is read from
the machine files and the UI, CLI and MCP source on main.

**Dropped.** A section for the Klartext reader and for `nc_sim` (no user
path). A line in the Router list for the 3040 (wrong kind).

**Cost to change.** When a later PR gives the Klartext reader or `nc_sim`
a user path (a dialect name, a menu entry or an MCP tool), that PR or a
later docs batch adds the guide text. One paragraph each.
