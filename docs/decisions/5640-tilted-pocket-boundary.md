## #5640 - An include boundary that adds no area is refused; boundaries are judged along the tool axis at the door

**What was decided.**

- An include boundary is a union with the area (step 4 of the area law).
  On a clearing kind (the pocket family), an include that lies wholly
  inside the area that the operation already machines adds nothing. It
  was accepted without effect, and the path ran outside the loop that the
  user meant as a limit. Generation and the preview now refuse it by name
  (`INCLUDE_ADDS_NOTHING`). The refusal names the control that does limit
  the area: the closed Boundary on the side that holds the loop, or an
  exclude. An include that lies inside an earlier include is refused with
  words that name that include.
- The include stays a union. An include that adds area works as before,
  down to a sliver (0.02 mm past the edge widens the path; pinned).
- The closed Boundary keeps its documented side rule: Side A machines the
  side that holds more of the operation's own area, Side B (`outside`)
  the side that holds less. For a loop inside the area, Side B keeps the
  pocket inside the loop. The pinning test shows this at 0, at `a` 90 and
  at `a` 30 / `b` 20.
- The Apply door (`area_pick_issue`) refuses an open, include or exclude
  boundary that is seen edge-on along the operation's tool axis. The
  check reads the picks in the tilted plane, so it holds for 3+2 too.
  Before, generation refused it with the "from above" sentence.
- The pick door of a tilted pocket: when the world-Z walk refuses a pick
  as a collapse "from above", the door now gives the generator's own
  refusal of a tilted selection ("a tilted plane cannot yet index a picked
  selection - pick a whole model instead"). It refuses nothing new.
- `boundary_include.rs` is a split of the pure law in `boundary.rs` (the
  400-line law); it reads no world. The whole area law (`boundary`,
  `boundary_turn`, `boundary_ctx`) lives in `app::operation` today; moving
  it to a domain crate is a refactor of its own, not part of this fix.
- `GENERATOR_OUTPUT_VERSION` goes from 4 to 5 (the #3704 law). The first
  head of this PR took 3 to 4; `main` then took 4 for #5781, so the merge of
  `main` (commit 89c44578c) made this law 5, and a cache of the #5781 law
  alone (version 4) also reads Stale. The version 3 and 4 numbers below are
  the numbers of the first head; the merge recaptured the stamps and
  restamped the example caches (stamp lines only) at version 5. The refusal
  changes the generator's answer for unchanged inputs, so a cache that the
  old law left (the include on the op, the path over the whole area) must
  not read Fresh after load and post. Every saved cache reads Stale once
  and clears on regenerate, the same one-time churn as earlier bumps. The
  three test stamps captured at version 3 are recaptured.
- The committed example caches are restamped, not rebuilt. In the 22
  projects whose stored stamp was current at version 3, each stamp is
  swapped for its version-4 stamp; the caches and `.nc` programs stay
  byte-identical. A rebuild on the Linux lane (`cargo xtask catalog`) moved
  two programs (`adaptive-pocket.nc`, `first-continuous-4axis-part.nc`) for
  reasons that do not belong to this PR, so it was dropped.
  `examples/first-part.camproj` and the three `guide-*` projects already
  read Stale on main (their stored stamp is neither the version-3 nor the
  version-4 stamp). They are left as they are, because a restamp would make
  an old cache read fresh.

**Why.** The issue's reading shows the include changes nothing in every
frame, upright included: the area of a whole-model pocket already holds
the loop. So the fault is not the tilt. Boundary picks are already read in
the tilted plane (`boundary_ctx`). The fault is an accepted control that
does nothing (Prime Directive: refuse visibly).

**Coordinator decision (unattended, recommended option): the closed-ring
side rule is not changed here.** A first head of this PR made a closed
ring's Inside its interior. The pre-review found that this flips saved
projects on both sides (Inside and Outside; Face, the pocket family and
the 3D finishing) against the documented UI rule, with no notice. The
change was reverted. Whether a closed ring should mean "the inside of the
ring" is a separate question for the maintainer, filed as its own issue
with the migration need of saved projects.

**Considered and dropped.**

- Make an include clip (intersect) on a whole-model pocket. Dropped: this
  changes the documented law for every kind and every saved project, and
  the closed Boundary already limits the area.
- Refuse at the edit door. Dropped: the area that the include must add to
  is the generator's region walk. The door does not compute it. The
  refusal is at generation and in the preview (`region_of` draws nothing);
  `set_operation_area` still accepts the include.
- Refuse every picked selection on a tilted op at the create and edit
  doors. Dropped: create, paste and older projects would refuse where
  generation already refuses by name (`opframe_picks` pins that path).
- The refusal on the Face, contour, finish and ride families. Dropped: the
  issue is about the pocket family. A redundant include on a finish pass
  is pinned as harmless (`setup_align_3d`).

**Cost to change later.** An operation that has a redundant include on a
pocket-family kind now refuses at generation, and its message says what to
do instead. Lifting the refusal is one condition in `boundary_include.rs`.
