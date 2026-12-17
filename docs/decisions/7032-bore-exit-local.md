## #7032 - A local bore exit is an unresolved floor, not a confirmed blind floor

**Decided.** Recognition keeps its `Hole` record and its motion as they
were: a Z bore whose wall ends above the mesh's bottom plane stays
`through: false` and drills to its wall end, with no breakthrough. A new
typed reading, `drilling::floor_state(tris, &hole) -> FloorState`
(`Through`, `Confirmed`, `Unresolved`), says what the mesh proves about
the low end. `Confirmed` needs the existing floor evidence of
`mouth::caps` (a planar floor joined to the rim, or a drill point inside
the bore). A local exit into air, a stepped record whose narrow radius
does not match the bottom floor, or a non-finite record reads
`Unresolved`. MCP `detect_holes` with `model` reports it per hole as
`floor`. Coaxial eyes stay separate holes (the #5186 split is unchanged).

**Why.** The issue's bracket showed two hinge eyes reported as blind holes
with confirmed floors, though both bores open into an air gap. Motion on
the blind depth is the safe side: the drill stops at the wall end and
never reaches a feature further down the axis. The wrong part was the
claim of a floor. A separate reading fixes the report without changing
any toolpath, so no example catalog output moves.

**Dropped.**
- A `floor` field on `Hole`: `Hole` is built by struct literal in 161
  places over 124 files (hand-entered holes, tests), and no motion reader
  needs the state today. The reading costs one `caps` pass per hole, only
  where it is reported.
- A new `HoleType` (for example "open"): it would change grouping, the
  suggested operation and the UI type filter. That is a product change,
  not this bug.
- A breakthrough for an unresolved exit: refused by the issue and by the
  Prime Directive. Clearance past the exit is not proven (a later feature
  can stand on the axis), so no extra depth is added.

**Cost to change later.** Moving the state onto `Hole` (or into
`HoleGroup`) is a mechanical sweep of the struct literals; the reading
itself stays in `drilling/floor.rs`.
