## #2634 - 2D Chamfer with no picks on a part with no modelled chamfer lists its outlines

**Decided:** A no-pick 2D Chamfer on a part with no modelled chamfer at its
top plane does not refuse. It breaks every top edge, as before (#303, #2596),
and now adds one note naming one point on each closed outline it breaks:
the outer outline, and each pocket or hole rim. The note is per outline, not
per edge. Its text is "2D Chamfer: the part carries no modelled chamfer -
breaks every top edge, on the outlines at X.. Y.., ...; pick the edges to
break to leave some sharp". The note says "part", not "model", because a
stock source reaches the same branch.

**Why:** a refusal would change what generates and posts for every
sharp-edged part, and breaking every sharp edge is the normal deburr use of
the op. Before this change, the op broke every edge with no note, so the
user could not see what it would cut. The mixed case (#2635) already notes
its outlines in the same way.

**List length:** the list has no cap, the same as the #2635 mixed note. A
plate with 200 holes gets one note with 201 points. The two notes share no
cap. Adding one would be a separate change that touches both notes.

**Cached toolpaths:** the stamp does not change, so a chamfer toolpath
cached in a project saved before this change keeps no note until it is
regenerated for another reason. This is accepted. The toolpath itself is
unchanged, and a stamp bump would invalidate every cached chamfer toolpath.

**Dropped:** refusing and asking for picks; keeping the silent behaviour; a
per-edge list (too long, and the ride works per outline). The comment on
the no-bevel branch in `chamfer_ride.rs` (#2596) still reads "breaks every
top edge, as before". It is left as it is, and this file records the note.

**Cost to change later:** low. One function (`no_bevel_note` in
`chamfer_ride_note.rs`) and two tests.
