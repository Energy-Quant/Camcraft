## #5606 - an unset open sketch chain cuts in its drawn direction

**Chosen:** in a 2D Contour on DXF sketch chains, an open chain with no
side (the centerline, operation side Auto, no per-chain Left/Right) is cut
in its drawn direction - the direction `authored_reversed` already reads for
a sided chain (#4717): the first imported primitive of the chain sets it.
The per-chain `reverse` override cuts it the other way. The operation's
`climb` no longer moves such a chain. The issue's option 2 (drawn is the
default), with its item 3: each such chain gets a path note, `<chain>: open
centerline cut in its drawn direction` or `... against its drawn direction
(reversed)`.

Not changed: closed chains (climb and `reverse` as before, grouped or one
by one); sided open chains (Left/Right ride in climb order, as before);
open model edge runs (`contour_open`, no drawn direction exists for a
mesh edge, they keep climb); the open sketch chains of other kinds (Plasma,
Chamfer, Slot, Engrave do not go through this generator). The lead-in and
lead-out of an unset chain stay on the same side of the line as before: an
unset chain's new path is exactly the old path of that chain with its
`reverse` toggled, or the old path itself.

**Saved projects - behaviour changes, stated plainly.** A saved project with
an unset open sketch chain whose drawn direction disagrees with the old law
(drawn against the canonical order with `climb: true`, or along it with
`climb: false`) cuts that chain the other way after this change: it starts
at the other end of the line. Its cached toolpath reads **Stale** once on
open (a stamp salt, `open-centerline-drawn-5606`, written only for such
chains), so the change is never silent: the old cached path is not posted
as current, and the operation must be generated again, where its notes name
each chain's direction. Every other cached path keeps its stamp byte for
byte (the #4717 legacy stamp pins stay as they are). A saved `reverse` on
an unset open chain now means "against the drawn direction" instead of
"against climb". To restore an old path for one chain, toggle that chain's
Reverse. The commit says `BREAKING CHANGE` (an incompatible post-output
change for those files, docs/process/release.md).

**Why no project-file migration:** the process (AGENTS.md and its layers)
does not require one: it requires a breaking change to say so, which this
one does. The project format's own convention (`project/mod.rs`, the
ladder in `project/file.rs`) keeps old files cutting as before when the
file grammar changes - a new key whose absent value is the old meaning,
or a rewrite of a stored value whose meaning moved (v68 Drill tip, v76
Deburr width). Here no key and no stored value change meaning in the
grammar; the generator's law changes. The repository's precedent for a
generator law change on unchanged stored values is a stamp salt that makes
the affected caches Stale once (#2848 rotary picks, #3452 part-off kerf,
#5681 thin stock, #4717 here in the same file), and this follows it. The
old law is the reported defect (rows that must start in air started over
metal), so keeping it for old files would keep the defect in them.

**Considered and dropped:**
- An operation option (`direction: "drawn" | "climb"`, the issue's option
  1) with absent read as the old law. Dropped: every new file that holds it
  needs a conditional version rung above v98 (and an older reader that
  drops the key cuts the other way, so it must refuse the file), plus a
  UI control and MCP schema, to keep a law that the per-chain Reverse can
  already reproduce chain by chain. It can be added later without moving
  the new default.
- Keeping `climb` as the lead side law of an unset chain (lead on the air
  side of a climb walk relative to the new direction). Dropped: the lead
  of an unset chain sat on the same side of the line for both climbs
  before; keeping that side makes the new path one of the old reachable
  paths (old path with Reverse toggled) and leaves the lead geometry
  unchanged.
- Salting the stamp of every operation with an unset open chain. Dropped:
  it would stale caches whose cut does not move; only a chain whose walk
  turns salts.

**Cost to change later:** the law is one line in
`contour_sketch_open::generate` (`drawn_forward`) and the stamp salt is
`contour_sketch_pick::stamp_drawn_centerlines`; an opt-out option would be a
new Contour key that selects `item.eff_climb` there again.
