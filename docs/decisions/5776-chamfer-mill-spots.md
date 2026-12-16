## #5776 - A sharp chamfer mill spots in a Drill operation

**What was decided.**

- The Drill operation's tool family (`tool_law::HOLE_CYCLES`) now holds
  the chamfer mill (`ToolKind::Taper`). It is listed last, so the catalog
  hint of an empty rack still suggests a drill. One `taper` entry can be
  the 90 degree spot-and-chamfer head: a Drill (Spot) and a 2D Chamfer
  both mount it, and the post calls one T number for both.
- A chamfer mill runs the Spot cycle and nothing else
  (`motion::drilling::spot_cone`):
  - On Auto it spots (`auto_kind`: the tool's kind speaks first, as a tap
    taps). Its default bottom is the spot dimple (`SPOT_DEPTH` below the
    mouth), not the hole's floor (`drilling::spots`).
  - Any other cycle with it (drill, peck, deep, tap, floating tap, bore,
    back-bore, ream, fine bore) is refused by name at the hole, in the Z
    kernel and in the cross (radial) kernel.
  - A flat or ball tip stays refused. The operation door already refuses
    it for every operation (#3368, `unread_tip_refusal`), and the kernel
    refuses it again by name.
  - A dimple deeper than the cone (`diameter / 2 / tan(tip_angle / 2)`) is
    refused by name: below that depth the full diameter would plunge.
- A new Drill is offered a hole tool before a chamfer mill. The quick-add
  and the feature list mount the last fitting tool, so the chamfer mills
  are listed first (`tool_gate_order`). The Slot and 3D Finish orders
  moved to that file unchanged. The hole-group pick does not fall back to
  a chamfer mill.
- The lathe workholding table (`lathe_workholding_kinds`) builds each kind
  with the first catalog tool its door takes. With the wider family that
  became a V-bit for the Drill, refused for width before the chuck limit
  the test pins. Every production pick of a new Drill's tool (quick-add,
  feature list, hole groups) already offers a hole tool first, so only the
  fixture changed: its Drill tries the chamfer mills last, as the
  quick-add does. The test's intent is unchanged.
- The stock simulation and verify needed no change. They pick the cutter
  shape by tool kind on every move (`stock_sim_plan`: a chamfer mill is
  its cone), so the spot's dimple is the cone's. The pin: the #897 case
  verifies with no finding; a 10 mm disc plunged 2 mm would cut the 7 mm
  mouth. The post writes the Spot cycle as it does for a drill (G81 to
  the dimple on the Fanuc post).

**Why.** The issue's "smallest change that closes it": no new word in the
project file, no new tool kind, no change to tool numbering. Every
refusal that stayed is still true; only the Drill's family widened, and
only to the one cycle a pointed cone can run.

**Considered and dropped.**

- A spot drill kind of its own that a Drill and a 2D Chamfer both take
  (#897's sketch, PR #6613). It is a new word in the project file and a
  larger change. It can come later: this law does not block it.
- Two tool entries allowed to share a number when stated to be one tool.
  It weakens the duplicate-number refusal, which guards a real crash
  (two different tools called by one T word).
- Auto keeps drilling with a chamfer mill and only an explicit Spot
  spots. Rejected: Auto would then pick a Drill or Peck cycle that the
  hole law refuses, so Auto with a chamfer mill would always fail.

**Cost to change later.** Small. The law is one kernel file
(`spot_cone.rs`), one row in the family table and one sort rule. A spot
drill kind would add its own row and could reuse `spot_cone`'s checks.
