## #3327 - 2D Adaptive takes a start pick (first slice)

**What was decided.**
- The 2D Adaptive takes the start pick only (new capability `PickCapability::RegionStart`). The entry of the first pass - the helix or the dive - stands at the pick. The exit pick stays refused by name, and the next slice of #3327 is the exit pick.
- A pick is a wish. The plan runs its own checks from the pick (crossing law, budget, rest limit). If the HSM plan cannot grow from the pick, the operation is refused by name. It does not fall back to the Offset rings, and it does not move the pick.
- Refused by name: a pick outside the area the tool centre can reach (this includes a "Do not touch" keep-out, which is cut from that area before the plan), a helix that does not fit about the pick (the helix is never narrowed for a pick), the Ramp and Arc entries, the Trochoidal method, rest machining, a tilted operation, and Pass starts at Inside or Outside.
- The no-pick path is the old code path unchanged. A test compares the two byte for byte.
- A pick Z is not read. The path says so in a note, as the 2D Offset does.

**Why.** The maintainer said yes on 2026-12-17 (comment 3327#7820768731) to push the picks on the old planner now. The seat seam of `hsm_passes` (`EntryRoom`) already exists for a proved pre-drilled hole, so the pick reuses it. No new algorithm.

**Dropped.**
- Narrowing the helix to fit, as `choose_entry` does for its own spot: it would move the user's helix radius in silence.
- Ramp entry at the pick: the ramp descends along a line, and the plan has no entry room for it. Next slice, if wanted.
- Exit pick in this PR: the end of the last pass is set by the growth and closing laps (`grow`, `lift`); the Adaptive spiral has no exit seam. It needs its own design.
- Seeding by a pick when a pre-drilled hole is proved: the pick wins, and a note says the hole is not used.

**Cost to change later.** The capability variant and the refusal list are in `pick_kinds.rs` and `pick_adaptive.rs`. A later exit slice changes `RegionStart` to `Region`.
