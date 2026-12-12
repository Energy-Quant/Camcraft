## #5612 - 2D Pocket: entry Ramp with no ramp angle rides the default 3 deg

**What was decided.** A 2D Pocket (planar ladder) with entry Ramp and no
ramp angle (neither `links.ramp_angle` for the entry nor
`links.approach.ramp_angle`) descends at no more than
`links::DEFAULT_RAMP_ANGLE` (3 deg):

1. The single chord from the tool's XY stands only where it is proved and
   no steeper than 3 deg (the rule #1664 gave the bore-side contour).
2. Else the ramp zig-zags along the level's first cut at 3 deg (the same
   `ramp_fallback` the ring ramp of #1609 and the Bore of #1665 use). This
   also covers the blocked chord, which before substituted an axial dive
   into solid with a note only (the follow-up on the issue: level 1 of the
   reported part was a straight 6.6 mm plunge, and Verify said ok).
3. Where no 3 deg ramp fits along the first cut, a helix stands in, named
   (`entry: <why> - helix entry instead`).
4. Where no helix fits either, the operation is refused by name with the
   new `approach::RAMP_ENTRY_REFUSAL`, which the ladder's
   `approach::refusal` turns into the operation's error.

5. The same rule holds for every entry of a no-angle Ramp, not only the
   level entry (review of #5742): a pass restart into a later piece of
   the area (`entry_restart`) takes the ramp along the pass, else a helix
   that closes on or links to the start clear of every cut, named, else
   the `RAMP_ENTRY_REFUSAL`; and a helix stand-in that crosses an earlier
   cut (`helix_cross_fallback`) is refused by name instead of diving. One
   predicate, `descent::no_angle_ramp`, decides it for all three places.

   Consequence: a pocket whose solid pass restart has no ramp or helix
   clear of the cuts is now refused where it used to plunge with a note
   (the Zigzag round a pin in `avoid_pocket` is one; its Do-not-touch
   check now runs with the 3 deg angle set, and the no-angle case is
   pinned as refused). Setting a ramp angle, or another entry, keeps the
   old named plunge (#5730 tracks those).

   The refusal text therefore names "a smaller helix radius or another
   entry" only, not "set a ramp angle": that advice would lead to the
   plunge the refusal prevents, until #5730 lands. The `helix_cross_fallback`
   arm is pinned by a unit test on a hand-built level
   (`descent_dive_tests.rs`).

**Why.** The issue's "Done means": no descent steeper than 3 deg when no
ramp angle is set, as the ring and Bore entries already do. A steep chord
or a substituted plunge into solid is a silent wrong answer (Prime
Directive). The helix and the refusal are the existing fallback order of
the entry family (M11.3), so nothing new is invented.

**Considered and dropped.**
- Dropping the chord entirely (always zig-zag). Simpler, but it changes
  every gentle chord too; #1664 already keeps a chord within the angle.
- Keeping the named axial dive as the last resort for a centre-cutting
  tool. It is what the follow-up reported as a P1 (a plunge into solid with
  Verify ok); the brief asks for a helix or a refusal.
- A Verify warning for every named stand-in dive of a plain pocket. That
  is a wider change of the operation warnings (today only start-side
  passes, #3884, turn stand-ins into warnings) and is filed as its own
  issue; this PR leaves no such dive in the no-angle Ramp level entry.

**Not changed (scope).** A Ramp entry with a ramp angle set keeps its
behaviour (the zig-zag at that angle, a named dive where the first cut is
too short). The ring and Bore ramps (a centre-cutting cutter keeps its
axial plunge on a hole's axis, pinned by `bore_entry`), the Ramp level
transition, and the named restart plunge of the other entries (#2265)
are unchanged.

**Cost to change later.** Small: the rule lives in `plan_arm`, `plan_core` and
`no_angle_ramp` of `crates/motion/src/machining2d/descent.rs`; a per-tool ramp
limit (#5447) would replace the constant at that one place.
