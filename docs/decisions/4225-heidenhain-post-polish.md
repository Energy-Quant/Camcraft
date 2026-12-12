## #4225 - Heidenhain DIN/ISO post: no F0, a G207 Q200=0 warning, no tilde

**What was decided**

- A cutting move whose feed rounds to `F0` is refused by name. The move is
  not posted. The refusal is written once for each program.
- A `G207` definition with `Q200=+0` gets the comment `; WARNING G207
  Q200=+0 - ...` in the block before it. The program posts.
- `clean()` removes `~` from the setup, operation and tool notes.

**Why**

- The post writes F in whole mm/min. A refusal changes no word of a program
  that posts today.
- In the app, each `message()` of a post blocks the whole program
  (`assets/posts/AGENTS.md`). The issue asks for a warning and not a
  refusal, so the warning is a program comment.

**Dropped**

- A decimal feed word. We did not confirm in the manual that the DIN/ISO
  mode of each supported control reads a decimal F.
- A `message()` for `Q200=0`: it blocks the post.
- The same comment for `G206`. The issue names `G207` only.

**Cost to change later**

- A decimal feed needs `ff` to keep the fraction, and a manual reference.
- The golden `crates/app/tests/golden/nc/heidenhain/tap_plate.nc` has the
  comment line. A change of the text updates that golden.
