## #3366 - Wire sharp corners: what the leftover note says

**Decided.**

- The one `sharp inside corners stated` note names the two cases: an
  inside corner keeps the wire radius plus the spark gap, and a notch or
  slot narrower than twice that value stays uncut.
- With skim passes, the path keeps the note of the last pass only. The
  note ends with `(after the last pass, skim N)`.

**Why.** The worst rest can be a corner or a shallow notch, and one text
is true for the two cases. No pass stands nearer the profile than the
last pass, so the rest of the last pass is the rest of the part.

**Dropped.** A second note for a notch: the planner must then tell a
notch from a corner on a polyline with no feature data. Keeping the rough
note beside the final note: the verify line reads the first one, which is
the larger value.

**Cost to change later.** Text and one branch in `wire_passes`. The path
moves and the posted program do not change.
