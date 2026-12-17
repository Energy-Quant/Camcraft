## #7130 - A declared cut is credited in the block that has it, in each setup of the same hold

**What was decided.** The program verdict credits a declared cut (a mark
of Engrave or Trace, an edge break, a corner relief) when two things are
true. First, the cut was made in the block that the verdict reads: the
walk keeps the index of the first operation of the standing block
(`carry::Walked::block_start`), and a new block (#320) moves it. Second,
the setup of the operation holds the part as the verdict frame does
(`marks::in_frame`: the same setup, or the same alignment).

**Why.** A setup made with `datum_from` has the same hold and clips the
same block. The engraving stays in the stock, but its credit was dropped
because the setup name was different. The post was refused for a correct
part. The same filter dropped edge breaks and corner reliefs, so the one
rule is now used for the three.

The alignment alone is not sufficient (the review of PR #7273). Setup1
marks its block, Setup2 is flipped on a new block, Setup3 has the hold of
Setup1 on one more new block. The mark is not cut in that last block. Its
credit there forgave a real gouge along the path of the mark.

**Considered and dropped.**
- Credit only when each setup change in between is a clip or a carry
  without a turn. Dropped: a body that is flipped and flipped back is the
  same body, and the mark is in it. The block rule keeps that credit, and
  it refuses the credit on each new block.
- Map the credits of a setup with a different hold into the verdict frame.
  Not done here: that is #7263 (PR #7270).

**Not changed.** The budget of each mark, the limits of each break and
relief, and the gouges of a block left behind (they still fold into the
verdict). A cut deeper than its declaration is a gouge in each setup.

**Cost to change later.** Low: one predicate and one index. PR #7270
replaces `stock_sim_marks.rs`; the PR that merges second keeps the tests of
`setup_carry_credits`.
