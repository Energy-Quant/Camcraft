## #5318 - The start offset of the automatic sheet tabs is a length in mm

**Decided.** The plasma, laser and waterjet profiles take one start offset
for their automatic tabs (`tabs.start_offset`, mm, default 0). The first
automatic tab of each contour that takes automatic tabs (each outer
contour, and each contour that a tab override gives its own) has its ideal
place moved this far along the kerf ring, counter-clockwise, from the
middle of the ring's longest segment. The offset wraps around the ring.
The other tabs follow at the same pitch, and each tab then slides clear of
the sharp corners and the manual tabs as before. The spacing bound still
holds, because the offset only moves the start of `spread`, and `place`
still adds tabs until no stretch is longer than the spacing. The door
accepts 0 to 100000 mm. It refuses a value that is not finite, a negative
value, a larger value, and a non-zero offset when no contour asks for
automatic tabs, each by name. Manual tabs and suppressed tabs do not
change. The offset is in the op record, the project file (additive key,
written only when not 0), the cache stamp (only when not 0), the
`edit_operation` params patch and a row on the Passes tab. The row shows
only with automatic tabs.

**Why.** The other tab numbers (the width and the spacing) are lengths in
mm along the cut, so a length reads the same way on the page and in a
file. A length also means the same thing on every contour. A fraction of
the pitch would move each contour by a different length. In spacing mode
it would also move a tab by a different length when the count changes.
The offset goes through `tabs::lay`, so each reader of the laid tabs gets
the same places as the cut. An offset of 0 adds 0.0 to the start, so every
older program posts the same bytes. New goldens, written by the code from
before this change, pin this for a plasma and a waterjet cut with
automatic tabs.

**Dropped.** A fraction of the pitch (see above). An offset for each
contour on the tab override (the issue allows one; one value on the
operation covers the request in #5169, and an override field can be added
later without a change to the file's other keys). Negative offsets (the
offset wraps, so a negative one is the same as `len - |offset|`. One sign
keeps the refusal simple). An offset measured along the travel direction
(a reversed contour would then move its tabs the other way when the user
flips the cut direction).

**Cost to change.** Small. Only `tabs_auto::spread` reads the value. A
per-contour value would add one optional field to `TabOverride` and the
file's override object.
