## #897 - Spot drill and center drill kinds, spot to a diameter, drill cutting data (slice 1)

**Decided (several choices, each with its reason and what was dropped):**

1. **Two additive tool kinds, no new `Tool` field.** `SpotDrill` reads `tip_angle` as the point's
   included angle. `CenterDrill` reads `tip_diameter` and `width` as its pilot (diameter, length) and
   `tip_angle` as the countersink cone's included angle. This is the #3573 form (reamer and counterbore
   reuse `tip_diameter` and `width`). *Why:* a new field would touch the stamp, `same_shape`, the DTO
   and every `Tool` literal. *Dropped:* dedicated `pilot_d` and `pilot_len` fields (the research
   comment's proposal). *Cost to change:* a later migration of those three keys.
2. **The project file stays at its version.** The kind words `spot_drill` and `center_drill`, and the
   cycle word `{"spot_to": {"mouth": mm}}`, are additive: an older build refuses them by name (serde
   unknown variant), as it refuses `reamer` today. `PROJECT_VERSION` is not stepped. The tool library
   file steps to version 10 (`SPOT_KINDS_VERSION`) only when it holds one of the new kinds, so an older
   reader refuses the file by its version, as #3573 did with version 9.
3. **Spot to a diameter is a cycle choice, not a new operation field.** `CycleChoice::SpotTo { mouth_um }`
   (whole micrometres, like the fine-bore shift) is the Spot cycle, cut as deep as the point needs to
   reach the stated mouth: `depth = mouth / 2 / tan(point / 2)` (`tools::spot_kinds::spot_depth`, a pure
   function). *Why:* an `OpParams::Drill` field would break about 130 literal constructors and the
   hand-kept stamp digests; a choice variant touches only the cycle's own sites, and the plain `Spot`
   (2 mm dimple), `Drill`, and every posted program keep their bytes. *Dropped:* `spot_diameter` on
   `OpParams::Drill` and `CycleParams`. A twist drill can also spot to a diameter (its point is the same
   cone). A stated Bottom beside a stated mouth is refused (two depths), as is a mouth wider than the
   tool, a depth past the flutes and a hole too shallow for the mouth - never silently shortened. A
   mouth wider than the hole still raises the existing gouge warning on a model without a chamfer and
   blocks the post; this slice adds no chamfer-band exemption (dropped: it would weaken that check).
4. **One spot drill spots and chamfers as ONE tool number.** The 2D Chamfer accepts `SpotDrill`
   (`tool_law::CHAMFER_2D`; its point is the same cone with no flat). The Deburr, V-carve and 5-axis
   Deburr stay on `CONE` (Taper only). *Dropped:* letting two tool entries share a number.
5. **The center drill is stored, shown and made over MCP, and refused by name in every cycle and
   simulation.** No check reads its pilot and cone step yet, so a cycle would cut the pilot's length too
   deep. `spot_kinds::cycle_refusal` (the hole cycles) and `hole_kinds::simulation_refusal` (both stock
   simulations) say so.
   Its stepped verification is the later slice of #897. *Dropped:* modelling it as a plain cone now.
6. **Drill cutting data (`cutting_hole`, `tools::drill_data`).** A Drill operation's drill, spot drill
   or center drill gets a spindle speed (cutting speed at the tool's diameter, window middle) and a feed
   from feed per revolution at that diameter (a center drill: at its pilot). The numbers are our own
   conservative values inside public handbook ranges (provenance in the module). A spot drill takes 0.8
   of the drill feed, a carbide drill 0.8 of the HSS feed (own factors). The machine's spindle range
   and its Z-axis feed ceiling hold the numbers (a drill feeds along Z; the milling table reads X and Y). Apply writes `feed` and `plunge_feed` (the same
   number) and the tool's rpm as one undoable step. The tool needs a stated edge material; it needs no
   flute count (drill feed is per revolution). `cutting::tabulated` stays the milling set, so the power
   estimate still claims nothing for a drill. *Dropped:* seeding `tool_material` on the catalog drills
   (it would change what every catalog drill reads); drilling power (a later slice).
7. **No catalog rows, no tool-library row for the new kinds in this slice.** The shipped catalog
   (`assets/tools/catalog.json`, 1884 lines) is over the 400-line size rule and cannot grow. The reader
   accepts the new kind words. Recommended: a follow-up that adds the rows with their asset split.

8. **A spot drill only spots.** `refuse_solid_cycle` (every axial and radial hole cycle) refuses a
   `SpotDrill` on any cycle kind but Spot: Auto, Drill, Peck, Deep and Bore would cut a rigid point to
   the hole's floor, past its flutes. The refusal names the Spot cycle and Spot to diameter. *Dropped:*
   mapping Auto to Spot (it would silently choose a 2 mm dimple the user did not ask for).
9. **One flat-drill rule at the 180 band.** Every path (meridian, rest, verification, stock
   simulation, the stock atom) reads `Tool::is_flat_drill` (#3902): only a `Drill` in the band
   (`FLAT_DRILL_ANGLE_TOL` of 180) is flat. A spot drill has a point, so its sanity rule refuses an
   angle in the band by name, and no path can read it as flat while another reads a cone. Spot to a
   diameter refuses a flat-bottom drill by name (`spot_depth`). Pinned by
   `the_flat_drill_band_is_one_rule_for_both_kinds` and
   `a_spot_drill_at_the_flat_band_edge_keeps_its_cone`. *Dropped:* reading a spot drill in the band
   as flat (a flat "spot drill" is no spot drill); teaching the probe's angle guard the tool kind (a
   larger change to the verification code for a tool that has no use).
10. **One spotting rule, shared with #5776.** `drilling::spots` says which cycles cut a dimple: Spot and
   Spot to a diameter with each tool, and Auto with a chamfer mill. The Z kernel, the cross kernel, the
   break-through note and the Drill page's depth summary read it. Auto with a spot drill stays refused
   (item 8), and a chamfer mill keeps #5776's one cycle: Spot to a diameter with it is refused by name.
   A new Drill and the hole-group plan mount a tool that drills before a chamfer mill, a spot drill or a
   center drill, and a new 2D Chamfer mounts a chamfer mill before a spot drill. *Dropped:* Auto spots with a spot drill as it does with a chamfer mill (possible later;
   it opens a refusal, so it needs its own review).
11. **The piloted counterbore's passes (#4990) are not used for the center drill.** `pilot_pass` gives two
   flat atoms, a cylinder pilot under a flat face. A center drill has a cone between its pilot and its
   body, and its pilot cuts. The cutter of the checks (`verify::Cutter`) has no such shape, so the refusal
   stays. The refusal of the piloted counterbore that #4990 removed does not come back. The table test
   `drilling::tests_kind_cycle` pins each tool kind with each cycle.
12. **The kernel refuses a spot drill whose point is no cone** (an angle at or under 0, at or over 180, or
   in the flat band), as it does for a chamfer mill. The tool rule refuses it first; this is the second
   check, for a caller that skipped that rule.
13. **Open point: a spot drill on plain Spot with a stated Bottom may go deeper than its cone.** It goes down
   to its flute length, and its full diameter then cuts. A chamfer mill is refused there (#5776). The
   gouge check, the stock simulation and the flute check read this cut as it is, and a twist drill on Spot
   does the same on `main`. Thus the behaviour stays. A later slice can refuse it by name.

**Why:** the safety floor. Existing Drill operations and their posted programs stay byte-identical (no
`GENERATOR_OUTPUT_VERSION` or salt change: no existing input's output moves); the new paths refuse by
name where a check cannot read the tool.

**Cost to change:** items 1 and 3 are file words (`spot_drill`, `center_drill`, `spot_to`); a rename
needs a reader for the old word.
