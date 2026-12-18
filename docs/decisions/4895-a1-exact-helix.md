## #4895 - Step a1: the exact helix entry, its flat circle, and the start angle from the measured reference

**Decided.**

- The entry stage (stage 6, `EntryKind::Helix`) flies the exact helix of
  `docs/design/path-kernel-k0-rev3.md` 4.4:
  - pitch `p = pi * D * tan(a)` with the typed angle `a`, never rounded;
  - half-turns `n = ceil((top + clearance - floor) / (p / 2))`, at least 1;
  - start depth `floor + n * p / 2`; uniform pitch; the last depth is set to
    exactly the floor.
- The start angle (Q8 of the design). The maintainer measured it on his
  reference programs (2026-12-17). The rule: the helix ENDS at the angle S
  where the spiral (in the kernel today: the first cut) starts, and it
  starts `n` half-turns before S. Angles are about the helix centre, from
  +X, counter-clockwise positive.
  - Control 1 (D50): centre (0, 0), radius 3, 9 half-turns of G3 (4.5
    revolutions), start 180 deg at (-3, 0), end 0 deg at (3, 0) = S.
  - Control 2 (T pocket): centre (0, 28), radius 3, 9 half-turns, start
    270 deg at (0, 25), end 90 deg at (0, 31) = S.
  - Both: pitch 0.98786 (D6, 3 deg), start Z+0.4454 (above the stock top,
    in air), end Z exactly at the floor.
- Q8 is answered: there is NO shorter last half-turn. The flat circle on the
  floor is a full turn of two whole half arcs: S, S + 180 deg, S. This
  answer supersedes the Q8 text of the design and of
  `4895-helix-half-turns.md` ("the last half-turn of the flat circle is cut
  short"). The design file is not changed in this PR.
- S itself is an input, not a constant: the kernel derives it from the
  first cut (the helix circle is tangent to the cut at its start, so S is
  the cut start). The measured files do not say how S is chosen (0 deg in
  control 1, 90 deg in control 2); the seed and pick rule is step a2.
- An even `n`: the formula gives a start angle equal to S. The kernel keeps
  the formula; a law pins it. The reference has no even case.
- The exact form: the entry carries `Entry::arcs()`, one `EntryArc` for each
  half-turn (the helical arcs, then the two flat arcs). The helix moves of
  the entry (descent) and the flat circle (the lead of the entry) are
  samples of these arcs with chords within the stage chord tolerance (0.005
  in the law of the controls). The converter of `camcraft-motion` still
  writes the samples as lines; the G2/G3 output of the arcs is its own issue
  (the converter is its own shared stage, design 4.6).
- The proof `IntoMaterial` of a helix carries the typed angle (degrees),
  not the pitch, as design 4.4 says.
- A helix that does not fit is refused by name when the user asked for it:
  `HELIX_NO_ROOM` (both hands leave the cutter-centre area) and
  `HELIX_CORE` (the helix radius is above the tool radius). The radius is
  no longer halved, and no ramp is flown in its place. `SEED_NO_ROOM` stays
  the name of the seed check of step a2. As a fallback of another asked
  kind (a plunge that the tool cannot do, a ramp that does not fit), the
  helix is still tried, with its named fallback (law 4).
- Degenerate input is refused by name: `HELIX_GEOMETRY` (radius, angle, end
  angle or start out of range or not finite), `HELIX_TOO_LONG` (more than
  2048 half-turns, twice the old cap of 1024 turns).

- Review of PR #7437 (head 9846e9268), the class rule "check the exact arc
  and each sampled move against the applicable limits before returning an
  entry; reduce the input angle to a safe range or refuse it":
  - One shared check of the entry stage, `Ctx::clears` and
    `Ctx::circle_clears` (`entry/room.rs`), for the helix, the ramp, the
    plunge and the arc lead in air. A path stays in the legal room, and the
    tool keeps its full radius from each keep-out face along the exact
    moves (the chord tolerance is added for a sampled arc). For the exact
    helix circle, the inscribed and the circumscribed polygons stay in the
    legal room, and the exact distance from the centre to the keep-out is
    at least the helix radius plus the tool radius. Within the chord
    tolerance the check is on the safe side: it can refuse a helix that is
    clear by less than 0.005.
  - The sampled helix moves: the sample count follows the chord tolerance
    and the angle tolerance (half of the 0.01 deg of design 4.4 for the
    chord); each sampled move is then checked, and a steeper one is refused
    by name (`HELIX_SLOPE`).
  - The end angle is reduced to one turn before the half-turns are added;
    a value above 1e6 radians is refused (`HELIX_GEOMETRY`).
  - Rounded cutters: `HELIX_CORE` compares the helix radius with the flat
    bottom of the tool (the tool radius less its corner radius), not with
    the tool radius. A ball tool (corner radius = radius) has no flat
    bottom, so each helix is refused by name for it.

**Why.**

- Decision 10 of #4895: the angle is exact, the helix starts just above the
  stock and ends exactly at the floor.
- The maintainer's measured table fixes the start angle; no number was
  invented for it.
- Prime Directive: a helix that does not fit is a visible refusal, not a
  smaller helix or a different entry kind that the user did not choose.

**Dropped.**

- A shorter last half-turn of the flat circle (the design's reading of Q8):
  the reference has none.
- A pending test for the start angle: the measured value arrived before the
  PR opened.
- G2/G3 in the posted program in this PR: it changes the converter, a
  second shared stage.
- The tool limit of the angle (`HELIX_ANGLE` "above the tool limit"): the
  kernel tool shape has no such limit today; the recipe check of
  `MaterialChoice` (above 0 and below 90 degrees) stays.

**Cost to change later.** Low. One module (`entry/helix_exact.rs`) holds
the rule; the laws `helix_entry` pin it.
