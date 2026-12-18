# #7494: park and re-scope (the a2 seed pick has no reader on the side branch)

Decision taken unattended under **Autonomous always**, on the maintainer's
answer of 2026-12-18 ("take your recommended option; record it in a decision
file on the side branch and a plain comment on #7494; re-scope it into the a8
recipe work (#7591 line) rather than close").

## Finding

Issue #7494 asked that the side branch's 2D Pocket kernel kind
(`crates/motion/src/machining2d/kernel_pocket.rs`, `entry_choice`) take the a2
seed pick, and that the sync-4 pins that name #7494 be re-pinned afterwards
(`docs/decisions/4895-sync4-entry-checks-and-pins.md`, section 5). A scout and
a worker read the code on `side/path-kernel` (head 1b3ef3210) before any edit:

- `EntryChoice::pick()` is read only inside `entry::seed`
  (`crates/pathkernel/src/entry/seed.rs`). `seed()` has no caller on main or on
  the side, apart from its own law `tests/laws/seed_pick.rs`.
- The a1 helix is fixed to the first cut: its centre lies one radius off the
  start of the first cut, and the helix and its flat circle end at that start
  (`crates/pathkernel/src/entry/material.rs`). Decision
  `4895-a2-seed-pick.md` says the helix keeps its place, and that S goes to the
  boundary field (a3) and to the recipe (a8).
- So a `with_pick` or `seed()` call in `entry_choice` moves no move, and no pin
  could be put back. Eight of the 13 pins that name #7494 come from a1's flat
  circle after the helix, not from where the helix sits; they would not move
  with a working pick. Row 1 of the pin table (`kind_trace.rs:210`) needs no
  change.
- Only the rows that are "refused by the helix" could change, and only through
  a shared-stage change: (a) the entry stage puts the helix about S and links at
  depth from S to the start of the first cut (a new move through uncut stock;
  no file gives its rule), or (b) the order stage starts the first ring where
  the tangent helix fits, with S as a start hint (new input to the order
  stage). **Path kernel on main** says a recipe issue changes no shared stage.

## Choice

Park #7494 and re-scope it into the a8 recipe work (PR #7591 and the stack
under it: a3 #7473, a4 #7483, a5 #7495). The readers of the pick (the boundary
field and the recipe) exist in that stack; the side's Pocket kind takes S in the
sync that follows the merge of a3 to a5 into main, where the pick finally has a
reader. The issue stays open and claimed; no code changes on the side for it
now.

## Dropped

- **Call `with_pick` or `seed()` from `entry_choice` now.** A no-op; would leave
  all 13 pins as they are and make the issue look done.
- **(a) Helix about S plus a depth link.** Shared-stage change; the link rule is
  a design number that no file gives (the maintainer's).
- **(b) S as a start hint of the order stage.** Shared-stage change; new input
  of the order stage.
- **Close the issue.** The pins that name it are real; the maintainer asked to
  re-scope into the a8 line, not to close.
- **Track the flat-circle crossings here.** They come from a1's flat circle;
  they get their own issue if the maintainer wants them tracked.

Refs #7494
