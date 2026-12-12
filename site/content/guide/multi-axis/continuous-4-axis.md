+++
title = "Continuous 4-axis: rotary operations"
description = "Rotary Contour, Rotary Parallel, Rotary Offset and Rotary Flow: finishing and roughing work on a rotary."
weight = 3
+++

In continuous 4-axis work the rotary turns while the tool cuts. In CamCraft
this includes four **Rotary** operations: Rotary Contour, Rotary Parallel,
Rotary Offset and Rotary Flow. The first three machine a shape of revolution,
such as a shaft or cam blank. Rotary Flow follows picked guide chains.
Their settings, defaults and refusals are in the
[Multi-axis operations](@/guide/multi-axis/operations-multiaxis.md) reference; this page
covers what the reference does not: how the axis meets the machine, feed, posts
and a worked recipe.

## How the axis is found

On the Passes tab, **Rotation axis** states the operation's axis direction.
Without an operation axis, CamCraft uses the mounted machine's rotary line
through the work offset. With neither stated, it fits the axis from the mesh.
The model must agree with the resolved axis. A mismatch is refused by name.

Place the work offset on the rotary centreline. On an A table about X,
the axis runs along X. The posted letter comes from the mounted machine:
A on the Doosan DNM, microARC 4 or HRT210, and C on `millturn.mch`.
The machine check at post still judges reach and travel.

## Feed on a rotary move

`tormach.cps` uses inverse-time feed (`G93`) for simultaneous A-about-X
moves. Its time is the longer of two: the time for the tool to go
along the posted trajectory at the operation's feed, and the time for A to
turn at the rate that the machine file states. A move that turns A only
stays in `G94` with F in degrees per minute. `G94` comes back before each
move that is not a `G93` feed and at the section end. The machine file must
state the A rate (`max_normal_speed`), or the post refuses.
[Your first continuous 4-axis program](@/guide/getting-started/first-continuous-4axis-part.md)
reads such a program line by line.

`haas.cps` uses the same time law for an A about X, with
three differences that come from Haas's manuals. A move that turns A only
is a `G93` move too: in `G94` the control turns F into an A rate through
Setting 34 (the part diameter), which the post cannot see. A rapid that turns A is a `G93 G1` at the machine's
fastest stated linear feed, not a `G0`: in rapid, the Haas axes arrive at
different times. The F word is at most 45000, the largest `G93` F that the
Haas NGC manual allows. With the **Use rotary brake codes** option, M11
comes before the first `G93` move and M10 after the `G94`.

The other shipped posts write a plain F word without inverse-time or
degrees-per-minute conversion for a turning move. Where the machine file states a rotary's rate, the machine
check judges the move against it, and `fanuc-lathe.cps` refuses a C-axis
rapid when the machine states no C rate. For those posts, a control that requires inverse-time feed for simultaneous
moves cannot use the posted program as it stands.

## Posts for continuous rotary moves

Posts with TCP output write a rotary that changes while cutting:
`fanuc.cps` and `doosan-dnm.cps`. `tormach.cps` writes an A about X that
changes inside an operation without TCP: it turns each point into the
table's frame itself, keeps A counting past 360 (PathPilot does not roll A
over), and writes the moves that turn A in inverse time (`G93`), held to
the feed and to the machine's stated A rate. `haas.cps` also posts
continuous A-about-X moves without TCP, with the feed rules above. Posts
that do not support that mode refuse it. See
[Machines, kinematics and TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

The rotary operations run a radial field check: the cutter's band against
the fitted skin, the stock and the part, for gouges. A mesh imported coarser
than promised gives its excess back from the allowance, and past that the
operation is refused. The stock is the setup's stock solid.

## End faces and the chuck

Rotary Parallel finishes the whole model, and that includes its two end
faces, down to the axis. A bar on a rotary is held at one end. If the
model ends where the bar goes on into the chuck, a pass on that end face
is a cut through the bar. Rotary Parallel thus reads the stock. Where the stock
goes on past an end of the model by more than one tool diameter, the
centre of the ball does not go past that end: the end face is left, and a
note on the operation names the end. Where the stock ends with the model,
or goes on by one tool diameter or less, the end face is cut to the axis.
Make the stock as long as the real bar, so that CamCraft sees the material
that is there, and prove a program with an air cut. No setting changes
this rule.

Rotary Offset takes two turns of the rotary for each level that cuts. The
shipped microARC 4 file states no A travel limit and permits continuous A
counts. The former -360..360 travel refusal no longer applies. A custom machine
file can state A travel; the post refuses a count past that limit. This
does not verify the control settings, cables or fixtures of a real machine.

## A rotary on the right side of the table

The walkthroughs ([indexed](@/guide/getting-started/first-4axis-part.md) and
[continuous](@/guide/getting-started/first-continuous-4axis-part.md)) put the
chuck at the -X end: X0 is at the free end face of the bar and the bar runs
to -X. A microARC 4 can also sit on the right side of the table. Then the chuck
is at the +X end and the bar runs to +X from X0. What changes:

1. **Machine file.** The sign of the rotary `axis` vector is the direction
   sense of A (`assets/machines/AGENTS.md`). `tormach-770mx-microarc4.mch`
   states `[1.0, 0.0, 0.0]`. No machine file with `[-1.0, 0.0, 0.0]` ships.
   If your table turns the other way for a positive A, make a copy of the
   file and state `"axis": [-1.0, 0.0, 0.0]` on the `arc4` part. The Tormach
   post then negates its A words: a 90 degree tilt posts as `G0 A-90`
   (pinned by `a_reversed_a_vector_posts_the_angle_negated` in
   `crates/app/tests/tormach_fourth_axis.rs`). Do not decide by the side of
   the table: decide by the MDI check below.
2. **Part orientation.** Put the free end face of the bar at G54 X0 and the
   chuck-side end at +X. Y0 and Z0 stay on the A centreline as before. Rotary
   Parallel leaves the chuck-side end face of the model, now the +X end,
   when the stock goes on past it by more than one tool diameter; the note
   on the operation names the end. Make the stock as long as the real bar.
3. **Check the A sense on the machine.** In MDI, with the tool well clear,
   run `G0 A90` from A0. The side that faces the front of the machine (-Y) must come to the top. If
   the back comes up, the sense is reversed: use the other sign of `axis`
   and post again. Do not run the program before this passes.

This page has no simulator reading for a right-side program, and none for a
PathPilot setting that also reverses A. If you set such a setting on the
control, A is reversed two times (once in the post, once in the control), so
use one of the two only, and prove it with the MDI check above and an air cut.

## Recipe: finishing a shaft on an A table

1. Mount the Doosan DNM or microARC 4 machine, and its post.
2. Import the shaft with its axis along X, and place the work offset on
   the rotary's centreline.
3. Add **Rotary Offset** to rough: set the radial **Stepdown** and the
   top and bottom stations.
4. Add **Rotary Parallel** with the ball tool, Cusp height 0.05, lead and
   lag at zero.
5. Run both and read the refusals, if any. Post with the Doosan post.

## Rotary Flow

Choose **Rotary Flow** in the desktop's **Multi-axis** group, or create a
`rotary_flow` operation through MCP. Use a ball-nose tool and pick guide
chains on the model. Two chains bound one band; three or more machine
successive bands. One helical chain can define a full revolution.
The operation checks the swept ball against the part. Its axis controls,
settings and refusals are in the
[Rotary Flow reference](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

## Not implemented

- Wrapping a 2D drawing (engraving text or a pattern) around a cylinder.
  Engrave and Trace cut flat planes; no operation unrolls a drawing onto a
  rotary.
- Inverse-time feed for arbitrary rotary configurations. The Tormach and
  Haas continuous modes cover an A table about X.
- A setting for an axial limit of Rotary Parallel. The stock alone decides
  which end face is left.
