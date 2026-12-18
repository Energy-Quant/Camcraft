## #7346 - 2D Contour reads the stock over its whole travel, and names a lead-out into stock

**What was decided.** A 2D Contour beside a wall (Outside or Auto) reads
the stock left by the program ahead over the whole travel of its plain
plan, not only over the band of one tool diameter beside the wall. The
travel is that band joined with the sweep of the tool's disc along each
cutting move (leads, links at depth, the passes that a radial stock to
leave pushes out of the band; each segment as a rectangle, an arc as chords
grown by their sagitta), less the part's own footprint
(`contour_travel::reach`). It is used for the entry read (`carry_need`)
of the picked-ring, whole-model and sketch arms, and for the first-level
read (`remaining_top`) of the picked-ring and whole-model arms. An Inside
contour keeps the region as before. A lead-out whose end stands under stock
above the operation's Top, while the entry carried nothing, gets one
`Exit into stock:` note (`contour_exit`). Outside and Auto Contour caches
with a lead, a radial stock to leave or finish passes read Stale once
(`stamp_7346`); without them the travel stays in the band, so the stamp
stays too.

**Why.** The band missed the lead and the radial stock to leave, so an
entry over uncut stock rapided into it (`RapidInStock`, the issue's input)
and a whole-model first level could start one stepdown too deep. The swept
rectangles are a superset of where the tool goes: a larger read can only raise
the material top, and `dives_into` still judges each plain entry, so a path
whose entries are in air keeps its moves. The lead-out case has no move law
that convicts it (the retract rises through the slot that the lead-out cut),
so the path says it by name.

**Dropped.** The box of the whole first plan (the issue's suggestion via
#7065, still a draft): it spans the gaps between separate rings, so one
diving entry would carry all entries from the tallest stock anywhere in the
box. A bounding box per move (a first try): a long diagonal edge or a
large arc read stock far from the tool. A salt on every Outside contour:
it staled caches whose path cannot change. A blocking warning for the lead-out: the cut is
real material at a known depth, not a gouge or a collision; the note is the
issue's minimum and keeps posting possible.

**Not changed.** The carried entry still feeds the whole carried depth in
one descent; `PlungeTooDeep` names that descent when it is deeper than a
level (as for #1559). The sketch arm gets the entry read, not the
lead-out note.

**Cost to change later.** Local: `contour_travel::reach` and `contour_exit` are
the two seams; a later stock read over the plan (#7065) can replace the
sweep without touching the arms.
