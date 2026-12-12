## #3364 - A tilted first operation gets no Manual Guide i blank

**Decided:** the Fanuc post writes `(NO BLANK BLOCK - FIRST OPERATION TURNS A
ROTARY AXIS)` in place of `G1902` / `G1900` when a motion record of the first
section commands A, B or C off zero. The engine publishes that fact as
`programFirstSectionTilted` before `onOpen`.

**Why:** the blank block states a size and an offset and no work plane. The
post sees a tilt only in a motion record, and the block goes out before the
first motion record. A missing blank costs the picture of the control's
simulation only. A blank in the wrong frame misleads the operator. This is
the refusal that the other undescribable stocks get.

**Details:**
- A table C turned off zero counts too: the bounds are the stock's bounds
  with C at zero.
- A non-finite angle counts as turned.
- Only the first section decides. The block is written once, ahead of it. A
  later tilted section does not move the blank's definition.

**Dropped:** expressing the work plane for the block (the public manual
facts recorded on #2769 give the block no such address, and no control is
available to check one); a script-side check, which is not possible because
the stream has no section-level tilt word; a new `PARAM` from the document,
which an external `.cnc` file would not carry.

**Cost to change:** remove the guard in `assets/posts/fanuc.cps`. The global
stays harmless for scripts that do not read it.
