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

**5. The 14 side pins that main's a1 changes are re-pinned to the new
readings (maintainer GO on #4881, 2026-12-17).** Main's exact helix (a1,
#7437) never makes a typed helix smaller and never flies a ramp or a
plunge in its place (`HELIX_NO_ROOM`), and it cuts a flat circle of the
helix radius on the floor after each helix. The side's 2D Pocket kind has
no seed pick yet (main's a2, #7464), so where its helix does not fit at
the start of the cut it is refused by name, and where it fits its flat
circle is a cut that later moves meet. Each pin below now asserts the new
reading with its cause; none is deleted, ignored or weakened into "ok or
refused". #7494 gives the 2D Pocket kind the a2 seed pick and puts the
readings marked #7494 back. The kernel route stays off by default,
experimental and held at the post; no default flips.

Readings were taken on the merge and on the side at
d06faa0f07bfe4cf617574d256b8583d679f2354 (a probe that ran the same cases on
both trees; not committed).

| Test | File:line | Before (side) | After (merge, pinned) | Cause | Follow-up |
|---|---|---|---|---|---|
| `kind_trace::an_asked_helix_on_a_trace_falls_back_to_a_named_ramp`, renamed `an_asked_helix_on_a_trace_is_refused_by_name` | `crates/pathkernel/tests/laws/kind_trace.rs:210` | the helix falls back to a named ramp; every law held | each start side refused at the Entry stage with `HELIX_NO_ROOM` at (0, 0); L1 held, L7 broken (the record has the cut, the kernel refused it, named), each other law refused with `HELIX_NO_ROOM` | a1: a trace has no area beside its curve, so a typed helix never fits, and no ramp is flown in its place | none: the refusal is the a1 rule on a trace |
| `registry::each_moved_kind_obeys_every_law` | `crates/pathkernel/tests/laws/registry.rs:200` | 2D Pocket held every law on both cases | still every law on every case; L3 lists the refused start sides by name (`RefusedSide`: square Outside; round island Inside and Outside, each `HELIX_NO_ROOM`); a listed side that plans breaks L3 (new pin `l3_order::l3_breaks_for_a_side_listed_as_refused_that_plans`) | a1: the 2 mm helix does not fit at the start of those sides | #7494 |
| `k6_pocket::pocket_inside_and_outside_cut_the_same_rings` | `crates/motion/tests/kernel_laws/k6_pocket.rs:151` | all sides plan | Outside on the island pocket and on the square pocket is refused with `HELIX_NO_ROOM` (`refused_by_the_helix`); the sides that plan are compared as before | a1: no room for the helix at the outer ring | #7494 |
| `k6_pocket::pocket_rings_do_not_lift` | `crates/motion/tests/kernel_laws/k6_pocket.rs:186` | island Outside lifts named | island Outside refused with `HELIX_NO_ROOM`; square Auto 0 lifts, island Auto each lift named, as before | a1 | #7494 |
| `k6_pocket::the_verifier_passes_each_kernel_pocket` | `crates/motion/tests/kernel_laws/k6_pocket.rs:314` | 0 crossings on each case (old 0) | Outside refused with `HELIX_NO_ROOM`; crossings pinned (`KERNEL_CROSSINGS`): square Waterline Auto 1, Inside 1, OffsetRings Auto 1, Inside 1; island Waterline Auto 0, Inside 2, OffsetRings Auto 29, Inside 4; round the parts Inside 2, Auto and Outside 0; each crossing has one move of a1's flat circle | a1's flat circle: the rings cut later run through it | #7494 |
| `k6_pocket::pocket_2d_readings_of_the_kernel` | `crates/motion/tests/kernel_laws/k6_pocket.rs:422` | disc / dog bone Inside: lifts 0, cross 0, col 0, over 1510 / 190, worst 173 / 170, full 0, breaks L6 | lifts 1 named, cross 2, col 1, over 1993 / 904, worst 180, full 2, breaks link L6; Outside unchanged | a1's flat circle at full width (28 chords, 16 over); the ring that runs through it keeps its chords, because the arc crossing law (`arc_cross`) refuses an arc that crosses another feed (disc 513 chords, 378 over, where the side cut 2 arcs and 5 lines; dog bone 837 chords, 568 over); the link to the next ring would cross the flat circle, a named lift, and the next ring enters down its cleared column | #7494 |
| `move_compare::the_kernel_pocket_cuts_the_arcs_of_the_old_planner` | `crates/motion/tests/kernel_laws/move_compare.rs:383` | 8 rings, old 8 | 9 rings read, 8 after the flat circle is read off (asserted: each helix ends in its flat circle, and it reads as one ring); the arcs as before | a1's flat circle is a closed run of arcs on the floor: an entry move, not a ring | #7494 |
| `move_compare::the_kernel_square_pocket_cuts_the_moves_of_the_old_planner` | `crates/motion/tests/kernel_laws/move_compare.rs:369` | 6 cases | 4 cases compared (Inside, Auto), flat circle read off; Outside (2) refused with `HELIX_NO_ROOM`, checked in `built` | a1 | #7494 |
| `ring_set::the_kernel_pocket_with_an_island_cuts_the_rings_of_the_old_planner` | `crates/motion/tests/kernel_laws/ring_set.rs:82` | 8 cases | 4 cases (Inside, climb and conventional); the 4 Outside cases refused with `HELIX_NO_ROOM`, checked in `built` | a1 | #7494 |
| `place_gap::the_kernel_island_pocket_with_auto_cuts_the_moves_of_the_old_planner` | `crates/motion/tests/kernel_laws/place_gap.rs:157` | 8 rings each | holds with the flat circle read off (`read`) | a1's flat circle read as a ring | #7494 |
| `k3_spiral_shapes::k3_the_wall_ring_does_not_cross_the_last_revolution_at_its_seam` | `crates/motion/tests/kernel_laws/k3_spiral_shapes.rs:116` | no feed crossing | T 4 and E 2 crossings at both chord tolerances, each with one move of a1's flat circle; no other crossing (the seam pin holds) | a1's flat circle: the spiral cut after it runs through it | #7494 |
| `k3_load::kernel_load_control_round_the_disc_and_the_dog_bone` | `crates/motion/tests/kernel_laws/k3_load.rs:94` | over: disc Inside 3507 / 833, dog bone Inside 2587 / 581, dog bone Outside CE 681 | 3506 / 832, 2586 / 580, 683 (main's); worst and unnamed unchanged | Inside: the link from the first ring to the second would cross the flat circle, so it is a named lift; on the side it was one feed at depth over the limit (the test puts that feed back and reads the side's count, `SIDE_INSIDE_OVER`). Dog bone Outside CE: the straight link of the side along the stock edge from the end of the first cut would cross the flat circle of the first helix at (2.397, -24.999), so the link runs back along the first cut (18 more feeds), and two of them read over | #7494 |
| `kernel_held::kernel_held_a_spiral_without_a_break_stays_complete_and_is_held_as_experimental` | `crates/app/tests/pocket_pass_start/kernel_held.rs:139` | blocked by the experimental mark only | complete; the post is blocked by the experimental mark and by 1 verifier `Crossing` (a move of a1's flat circle against the spiral); the refusal of the post names both | a1's flat circle | #7494 |
| `kernel_route::kernel_route_pocket_generates_verifies_and_is_held_at_the_post` | `crates/app/tests/pocket_pass_start/kernel_route.rs:115` | blocked by the experimental mark only | the post is blocked by the experimental mark and by 2 verifier `Crossing`s (one flat circle on each of the two levels); the refusal of the post names both | a1's flat circle | #7494 |

Shared test helpers: `refused_by_the_helix` and `closed_helix_refused`
(`k6_pocket.rs`) assert the named refusal and panic when a listed case
plans, so #7494 has to take each case off the list; `flat_circle::flat_circles`
(`crates/motion/tests/common/law_measure/flat_circle.rs`) finds the flat
circle after each helix of a toolpath.

Decided: keep main's a1 refusal and re-pin each reading with its cause.
Why: the maintainer's GO; a1 is the stricter rule (Prime Directive), and the
kernel route is held at the post, so no output gets less safe.
Dropped: the side's ramp fallback (it loosens a1); `#[ignore]` or a
known-fail on these pins (each reading is precise and pinned instead).
