## #3380 - An Adaptive fallback to Offset rings warns in a tilted setup too

**What was decided:**

- The tilted (3+2) arm of `operation::generate` adds the same
  `Warning::StrategyFallback` as the untilted arm, from the one shared helper
  `strategy_fallback`. Before, a tilted Adaptive operation whose planner
  handed an area to the Offset rings wrote the note but no warning.
- The helper reads the returned world path (`path_world`), not the local
  path. Tilting chords the arcs (`TiltedFrame::world_path`), so a move index
  read on the local path could name a different move in the program the user
  sees. The notes are the same on both paths.
- The pin uses an index of A 0, B 0: `Tilt::frame` gives a frame for it, so
  the job runs the tilted arm. A tilted index refuses a picked face ("a
  tilted plane cannot yet index a picked selection"), so the tilted run takes
  the whole `Milling-test.step` model as its source; its narrow band still
  falls back once, as in the upright test. Without the fix line the tilted
  warning list is empty (mutation checked).

**Why:** principle 1 of the UI/UX framework, "safety is visible": the
operation's warning count is what the band, the Browser and the status line
show. A fallback that only a note records is easy to miss.

**Dropped:**

- A tilt with a real angle in the pin. It needs a second fixture whose band
  still falls back when seen along a tilted axis; the A 0 B 0 index reaches
  the same code path with the known fixture.

**Follow-up (not in this change):** the tilted arm also lacks three other
advisories of the untilted arm: `drill_size::undersize_into`,
`cleanup_engagement_warning` and `machining2d::entry_warnings` with
`entry_not_recommended`. Each needs its own reachability check in a tilted
setup.

**Cost to change later:** one line in `generate.rs` and one test.
