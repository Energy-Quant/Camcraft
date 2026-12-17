## #4895 - Sync 4 of main into side/path-kernel: both entry checks, the planner choice, the k4 pins

Context: the fourth sync PR of `main` into `side/path-kernel` (#4881), so that
the switch PR #5332 (side/path-kernel -> main) is mergeable again. Main at
8912dd0798c571e34e0588fdcbcd0c7b96a4c325 is merged into the side at
d06faa0f07bfe4cf617574d256b8583d679f2354 with one merge commit. The maintainer
answered the air.rs question (answer A): keep both checks, measure the
crossings of `k4_order_link` again on the merge, and stop and ask if they get
worse.

**1. The air approach keeps both checks (`crates/pathkernel/src/entry/air.rs`).**
Decided: an arc-lead candidate of the air approach, and its straight line in,
must pass `ctx.clears(..)` (main, #4895 a1 review: the shared room check of
`entry/room.rs`) and `ctx.clear_of_level(EntryKind::ArcLead, ..)` (side,
#4300: the lead crosses no move of the level). The order is `clears` first,
so a candidate that leaves the room is not recorded as `LEAD_CROSSES`, as
before.
Why: the two checks prove different things. `clears` is `holds` (no stretch
leaves the legal room) plus the full tool radius from each keep-out face
along the exact move (with the chord sag of the arc). `clear_of_level` proves
that the lead crosses no cut, link or lead that the level already has. `clears`
implies the side's old `holds`, so `holds` is not called again. Neither
implies `clear_of_level`, and `clear_of_level` implies neither of the others.
A candidate that passes both is valid on both sides; this is stricter than
each side alone.
Dropped: the side's separate `ctx.holds(..)` call (contained in `clears`);
main's single `clears` gate (it would drop the #4300 level proof).

**2. The Settings planner choice refuses each phase-1 kind on this branch
(`crates/app/src/operation/planner_choice.rs`).** Not a text conflict: main's
#7382 (Settings "DEBUGGING V2 PATHS") calls `check_engine(kind, New)` to
refuse a kind that v2 does not plan. On main `check_engine(_, New)` refuses
each phase-1 kind. On the side it lets `KERNEL_KINDS` (Pocket) through, but
the side's dispatch takes the engine of each kind only from
`CAMCRAFT_PLANNER` (`planner_engine_for`), never from the Settings choice. On
the plain merge, Settings v2 with the variable unset would therefore run
Pocket on the old planner in silence, and main's pin
`v2_on_a_world_refuses_a_kind_by_name_with_no_v1_fallback` fails.
Decided: `check_choice` refuses each kind of `PHASE1_KINDS` by name under
Settings v2 with the variable unset (main's behaviour, word for word).
`override_of` reads the variable with the side's `PlannerSelection::parse`
(v2 when it names at least one kind, such as `new` or `pocket`; else v1), so
the Settings row tells the truth for a kind list. Two pin lines are added to
main's test for `pocket` and for an unknown name.
Why: no silent v1 fallback (law 4, #7382); a sync adds no feature.
Dropped: routing the Settings choice to the kernel for Pocket. That is new
wiring for the switch work, not for a sync. The cost to change it later is
small: `planner_engine_for` would read the world choice too.

**3. `room::planar` is restored (`crates/pathkernel/src/entry/room.rs`).** The
text merge was clean but did not compile: the side replaced `planar` with
`room_of` (#4236, the trace chain room) and dropped it, while main's new
`entry/seed.rs` (#4895 a2) calls it. Both functions are kept; `planar` is
main's text, unchanged.

**4. The `k4_order_link` pins (`crates/motion/tests/kernel_laws/k4_order_link.rs`),
measured on the merged logic.**

| Case | Crossings side | Crossings main | Crossings merge | Lifts side / main / merge | Full-width feeds, named (merge = main) | over, worst (merge) |
|---|---|---|---|---|---|---|
| disc Inside | 0 | 3 | 2 | 0 / 0 / 1 | 3, 0 | 3484, 180 |
| disc Outside | 0 | 3 | 0 | 0 / 0 / 0 | 0, 0 | 422, 145 |
| dog bone Inside | 0 | 3 | 2 | 0 / 0 / 1 | 3, 0 | 2564, 180 |
| dog bone Outside | 0 | 1 | 0 | 0 / 0 / 0 | 1, 1 | 748, 180 |

No case has more crossings than main, so the merge does not stop. Outside
reads 0, as on the side: #4300 proves each link clear of the leads (main's
3/1 came from the old #4254 air-line link). Inside: the 2 crossings and the
1 lift are in the flat circle of the exact helix entry of a1 (centre
(-0.098, -17.999) on the disc, reach 6 mm; the lift is 0.05 mm from the
centre and both crossings about 2 mm from it; the dog bone is the same,
moved by -15 mm in x). The lift is named ("the in-plane link would cross a
cut planned on that plane") and goes back down at the next entry. The
full-width readings equal main's pin: a1's flat circle cuts the floor under
the last helix turn at full width, and the test counts these feeds as entry
moves.
Decided: pin the measured values (`CROSSINGS` 2/0/2/0, `LIFTS` 1/0/1/0) with
the cause in each doc comment, and take main's `FULL_WIDTH` pin.
Dropped: the side's 0 crossings on Inside (a1 adds the flat circle, which
the side never had), main's 3/3/3/1 and main's lift count 0 on Inside (not
what the merged logic reads).
