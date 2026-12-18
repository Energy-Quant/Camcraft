## #7372 - A picked closed chain reaches Rotary Flow as a closed ring

**What was decided.**
1. The Rotary Flow guide resolver (`side_chains`, through
   `selection_chains::drive_chains`) now asks for the closing vertex of a
   picked chain that the model reports `closed`. The same request already
   served Trace edge follow (#6509). The panel's side chips read the same
   walk, so their side names follow the program.
2. The kernel's ring test (`rotary_flow_pair::closed_ring`: first and last
   point coincide) is unchanged. Its tolerance is not loosened.
3. Rotary Guided keeps the shipped read. It reads a guide as azimuth
   against the axial station, and it refuses an end loop either way, so a
   closing vertex changes nothing that it can cut.

**Why.**
- `feature::chain_points` drops a closed chain's closing vertex. On the
  reported stadium bar, each end loop is one closed chain. Its point list
  ran from (0, -17, 20) to (0, 33, 18) at X = 0, so the closing edge (a
  whole flat, about 29 to 130 degrees) was never walked. The closure read
  named the side as an open 0.70-turn arc, and the band was cut over that
  arc only. The result was a strip about 100 degrees wide, twisting along
  the bar, that the tool never touched.
- The model already knows that the chain is closed. The resolver is the
  layer that turns a chain id into points, so it is the layer that can
  give the ring back without a guess.
- Pins: `rotary_flow_closed_loops.rs` covers a stadium bar whose end loops
  are closed chains without a repeated vertex. Every 10-degree azimuth bin
  is cut at every 2 mm station. With the fix removed, the stations miss
  1 to 9 bins, twisting from 230-310 degrees at x = -14 to 310 at x = 10.
  A screw bar's corner helices (open chains, about 1.2 turns) still read
  their own winding. With every chain closed regardless of the flag, that
  pin goes red.

**Considered and dropped.**
- *Loosening `closed_ring`'s eps:* a one-turn helix has the same azimuth at
  both ends. A distance tolerance large enough to bridge a 100-degree flat
  would also make some helices read as rings.
- *Appending the closing vertex in `chain_points` itself:* about 20 other
  readers (pockets, chamfer, probing, contour auto-pick) consume the open
  form deliberately. Changing all of them is a much larger change than
  this bug calls for.
- *Closing for Rotary Guided too:* no cut changes, and the shipped Guided
  programs and the catalog goldens stay as they are without it.

**Effects.**
- Rotary Flow programs over closed-chain picks now cover the closing edge.
  On a round ring with many short edges, the dropped edge was small, and
  the change there is a sliver. On a part with a long straight closing
  edge, it is the missing face.
- Picks joined from several open runs into a ring are unchanged:
  `join_sides` already closed them.

**Cost to change later.** Small: one predicate (`closes_rings`) chooses
the kinds that get the closing vertex. Adding Rotary Guided, or moving the
closing into `chain_points` for every reader, is a separate change with
its own pins.
