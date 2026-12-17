## #7130 - Keep the pins of a declared cut in a same-hold second setup; main's #7263 code carries the rule

**What was decided.** PR #7273 keeps only its tests. Its code change is
dropped in a merge of main `7a30cf27a`, because main `1c6494626` (#7263,
PR #7270) moved the credit of earlier-setup marks, edge breaks and corner
reliefs into `crates/app/src/stock_sim_carry_credits.rs` and deleted
`stock_sim_marks.rs`, the file that this PR changed.

The rule that the pins hold: the program verdict credits a declared cut
(a mark of Engrave or Trace, an edge break, a corner relief) only when the
cut was made in the block that the verdict reads, and the setup holds the
part as the verdict frame does or its credit is mapped into that frame.

**Why.** The four new pins of this PR pass on main `7a30cf27a` without a
change of the source (`cargo test -p camcraft-app --test files_s --
f0_setup_carry_credits`: 11 passed, 0 failed). Thus main already does what
#7130 asks. A second copy of the rule in a different file would be dead or
would disagree with main. The pins stay, so that a later change of
`stock_sim_carry_credits.rs` cannot drop the credit in a `datum_from` copy
(the post refusal of #7130), or give a credit in a block that the mark is
not in (the review of PR #7273: Setup1 marks its block, Setup2 is flipped
on a new block, Setup3 has the hold of Setup1 on one more new block).

**Considered and dropped.**
- Write the block rule of this PR again on top of
  `stock_sim_carry_credits.rs`. Dropped: main already passes each pin, so
  the code would add nothing that a test can show.
- Close this PR without a merge. Dropped: the pins of the `datum_from`
  copy, of the block left behind and of the flip and flip back are not on
  main, and #7130 stays open without them.

**Not changed.** The source of the stock simulation. The budget of each
mark, the limits of each break and relief, and the gouges of a block left
behind. A cut deeper than its declaration is a gouge in each setup.

**Cost to change later.** Low: tests only.
