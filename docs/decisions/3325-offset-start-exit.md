## #3325 - 2D Offset: start and exit points seat the rings

**Decided:**

- The 2D Offset takes the Region pick of #3324. On each level the first
  ring starts at its point nearest the start pick, and the last ring runs
  on to its point nearest the exit pick. The ring order does not change.
  This is the law of the 3D Pocket (#3329), and its seating code is used.
- A pick can be up to 1.5 tool diameters from its ring (the same slack as
  the Contour and the 3D Pocket).
- The posted moves are judged after generation. A plunge, a helix or a
  ramp begins within that slack of the start pick. The Arc entry plunges
  in air off the stock, so the pick holds the point where its arc meets
  the ring, and that join lies within the slack. The last cut ends within
  the slack of the exit pick. Else the operation is refused by name.
- A first or last pass that closes no ring is refused by name.
- A tilted (3+2) Offset refuses a pick.

**Why:** the ring order is the engagement law of "Pass starts at" (#3316).
A pick that re-orders the rings could cut a full-width slot. The check of
the posted moves holds for each entry type, so no entry rule or link can
move a pick without a refusal.

**Dropped:**

- Re-order the rings so that the ring nearest the pick comes first: it
  breaks the pass side.
- Move a pick that is too far to the nearest ring: a silent move.

**Cost to change later:** small. The law is in
`camcraft-motion` `machining2d/offset_picks.rs`.
