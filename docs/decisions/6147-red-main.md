## #6147 - red main after XY arcs on the cut twin (#5590)

Chosen: fix the test, do not revert #5590.

Why: the red test used a face with arc turns as its "no twin" program.
#5590 gave XY arcs a twin, so that program is now cut by the layer. The
empty refusal list is correct. The new test
`the_layer_playback_of_an_arc_program_never_removes_more_than_the_field`
shows it through the playback path: a contour with corner arcs never
draws more removal in the layer than in the field, at each move half
travelled. Without the arc claim margin the same test fails (0.026 mm of
extra removal). The old assertions stay, on a bull nose face, which has
no twin.

Dropped: a revert of the #5590 merge (the behaviour is not wrong), and a
change that only removes or loosens the old assertions.
