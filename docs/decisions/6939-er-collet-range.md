## #6939 - A built-in ER collet clamps a per-series band below its nominal

### Option A: the nominal bore is the top of a per-series band

Chosen: a built-in ER collet (`builtin:collet:`) of nominal bore `d` clamps a
straight or Weldon shank from `d` down by its series' `collapse`, and not
below that series' minimum in `ER_SIZES`. ER11 collapses 0.5 mm, ER16 and
larger 1 mm: the numbers of the #3898 decision and of issue #4274. The smallest nominal that clamps wins when two bands
meet. A user collet and a plain bore (shrink, hydraulic) stay an exact size,
within the existing 0.02 mm slack. A shank no collet clamps is still refused
by name.

Why: `set_tool_holder` already accepts the shank through the holder's
min/max, and conversion then refused every non-whole millimetre (the 6.35 mm
shank in the ER20 test). The issue leaves the mechanism to the maintainer:
option A (a clamp range) or option B (add inch collets). A is the smaller
change. The in-repo series table states only the smallest and largest
nominal, so the collapse is a new field next to `min_bore` and `max_bore`
with the numbers that the repository already records (#3898, #4274). No
outside standard text was read. ER50: no record in the repository gives a
number, so its 1 mm is a choice (the value of the other large series).

Review round 1 (head 866c90968): one constant of 1 mm for each series let
an ER11 7 mm collet accept a 6.35 mm shank. The per-series field closes
that, and a test pins both limits of each series.

Dropped: option B (new inch collet rows). It would add catalog parts the
series table does not list, and a 6.35 mm shank would still miss every size
that is not one of those added rows.

Cost to change later: small. The band is the `collapse` field of
`ErSize` in `holder_library`. Inch collets would replace the built-in id
check.
