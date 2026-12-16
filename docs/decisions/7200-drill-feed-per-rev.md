## #7200 - Catalog drills state a feed per revolution from a cited drill chart

**Decided:** each built-in `DR-` and `DRJ-` row now states a feed of
`(0.016 x D - 0.0127) x rpm` mm/min, rounded down to 5 mm/min. This is the
public drill chart rule (0.001 in/rev for each 1/16 in of diameter, plus
or minus 0.001 in), half a tolerance below the rule. Example: DR-0600 goes
from 115 to 620 mm/min at 7500 rpm (0.0153 to 0.0827 mm/rev). The source
is recorded beside the data in `assets/tools/SOURCES.md`. A test in
`camcraft-tools` pins each drill row between the low end of the band and
the rule.

**Why:** the old rows stated 0.010-0.033 mm/rev, so a drill rubbed, and the
drill feed check (#2598) refused a normal op feed as an overfeed. The low
side of the band keeps the stated feed, which is also the overfeed limit,
on the careful side.

**Dropped:**
- A `source` key in each catalog row. Both catalog readers
  (`camcraft-tools` and the app's tool library) refuse an unknown key, so
  the change would touch two readers and the project format. A sibling
  file next to the JSON records the source with less risk.
- Rows with no stated feed. The issue offers it, but then a new Drill op
  seeds no feed and the post check has no limit at all.
- Lower rpm to the chart's 200-300 SFM for high-speed-steel drills. The
  rows state no tool material, and the rpm is in many goldens; the feed
  per revolution is the reported fault. `SOURCES.md` says to lower the rpm
  for a high-speed-steel drill.

**Tests that kept their meaning:** `hole_feed_rating` reads the feed check
against a tool that states 115 mm/min, so its setup now sets DR-0600's
feed to 115 with `edit_tool`. The `drill-overfeed` catalog case drills at
1000 mm/min (0.133 mm/rev, above the top of the band), so it is still
refused. The `first-part` case drills at the new 620 mm/min.

**Cost to change later:** edit the formula in `catalog.json`, the band in
`each_catalog_drill_feeds_inside_the_cited_per_rev_band`, and rebuild the
three catalog cases that use a drill (`cargo xtask catalog --case ...`).
