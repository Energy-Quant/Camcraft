## #2912 - Slot and Trochoidal Slot on a curved DXF centerline

Decided unattended by the issue worker (effort:max), 2026-12-07.

### 1. The curve is read from the live pick, not stored in the project

**Decided:** an open line-arc DXF chain becomes a new room of
`machining2d::SlotBound` (`Room::Path` with a `CenterPath` of exact lines
and arcs in world XY). It is built from the picked chain at each
generation and each preview, the same way as the straight centerline of
#1868. `a` and `b` of the operation still hold the two ends (the pick
seeds them), and the confine law still refuses ends that are not the
chain's ends. The project file does not change: no new field, no
`PROJECT_VERSION` step.

**Why:** the operation already reads its centerline from the pick at
generation (#1868). Each reader of the room (the generator arm, the
machine area, the preview outline, the WCS yaw) then reads one value. A
stored copy of the curve could disagree with the drawing. The two-point
`.camproj` slots and the straight #1868 slots keep their bytes, because
nothing on their path changes.

**Dropped:** a new `path` field on `OpParams::Slot` and
`OpParams::TrochoidalSlot`, with a version step. It would make the
operation self-contained, but it adds a format change, a second copy of
the curve and a law that the copy matches the pick. Cost to change later:
add the field and seed it from `SlotBound::center_path`; the generator
and the area take a `CenterPath` already.

### 2. The laws

- **Sharp corner:** a turn of more than 0.5 degree between two pieces of
  the chain is refused by name ("sharp corner of N deg at (x, y)"). A
  slot of a width cannot follow a corner: the outside wall would need a
  radius that the drawing does not have.
- **Tight bend:** an arc with a radius less than the half-width of the
  slot (0.01 mm tolerance, the slot fit tolerance) is refused by name,
  with the largest width that fits. At that radius the inside wall folds.
  With the law, each row of the cutter centre has a positive radius.
- **Narrower than the tool:** the straight-slot refusals stand (the
  #3475 create-time refusal of the plain Slot, the trochoid planner's
  own refusal), plus a curved-slot text in `slot_along`.
- **Trochoid loops on a bend:** the trochoid planner keeps its own
  containment law (`trochoid_loops::contained`). On a bend, loops over
  the whole channel (no loop width typed) can stand a few microns past
  the band, and the planner refuses them by name ("the centre line
  turns too tightly for loops this wide"). A loop width a little under
  the channel cuts. Not changed here: the law is the planner's, and it
  refuses, never gouges. The pin `a_curved_centerline_the_slot_cannot_follow_is_refused_by_name`
  holds the refusal; the golden uses a loop width of 3.8 mm in an 8 mm
  slot.
- **Machine area:** the sweep of the sampled walk at the half-width
  (`Region::sweep`), in the generator arms and in the preview. The
  entry and link proofs of the plain Slot use the sweep at the band
  half-width less the sample sag, so that a chord can only refuse a
  descent.

### 3. What a curved slot does not offer yet

Refused by name on a curved centerline: an end extension, a round floor,
a start or exit pick, a pre-drilled entry (plain Slot), arc turns at the
row ends, and a start or exit pick (Trochoidal Slot). Each needs its own
geometry along a curve. The straight slot keeps all of them.

### 4. Closed chains and several chains

**Decided:** keep the #1868 reading. A closed chain is read as a slot
outline only; a circular groove is refused as "not a slot outline". A
selection of more than one chain stays refused ("a slot on a DXF profile
cuts one chain"). One chain for each operation.

**Why:** the issue asks the user to choose how a closed chain is read,
because a wrong guess cuts in the wrong place. That needs a new
parameter and a UI choice. The safe option is to keep the refusal. Cost
to change later: a `closed_as` choice on the two kinds, and a loop
over chains in the arm.

### 5. No GENERATOR_OUTPUT_VERSION step

**Decided:** `GENERATOR_OUTPUT_VERSION` stays at 5.

**Why:** the stamp marks saved caches stale. Each input whose result this
PR changes was refused before (an open chain that is not straight), so no
saved cache holds an old result for it. The straight slots and the
two-point slots keep their output to the byte (the goldens do not move).
