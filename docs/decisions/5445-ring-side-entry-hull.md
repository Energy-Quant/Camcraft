## #5445 - A 3D Pocket plunge that skips the plunge law is proved against the stock's convex hull

**What was decided.** A 3D Pocket with rings started Outside gives the
ladder two stock outlines (`machining3d::OpenStock`):

- `band`: the sliced footprint of the stock (16 slices). The air band of
  the footprint was grown from it, and the ring plan reads it, as before.
- `clear`: the convex hull of the stock's facets
  (`pass_start_stock::hull`). It is never smaller than the stock at any
  height.

Each plunge of a ring level that skips the plunge law (`Ask::air`) is proved
against `clear`:

- the level's entry from the air (#1950, #5170): `hsm::air_at` on the band,
  and `in_air` on `clear` at the same point;
- the lead of a ring that is entered from the side (`lead_in`, `ring_lead`),
  for the level's first ring and for a ring that is entered after a hop;
- the keep-down link out to such a lead.

Where the proof fails, the ring takes the tool's own entry law
(`plunge_law::guard`): the asked helix or ramp, or the refusal by name for a
tool that is not centre-cutting. With no `clear` outline, a ring level has
no such plunge at all.

This is true for both paths of rings started Outside: the air band of a
tool that is not centre-cutting, and the plain band of a centre-cutting tool
or of a user's area. Before, the first path read the sliced footprint for
its leads and its level entries. A stock with a flange between two slices
then got a plunge through the flange (review of PR #5631).

**Why.** The Prime Directive. The plunge law is skipped on the word of the
outline. Slices are a sample of the stock. A sample can miss metal, so it
cannot be the proof. The hull cannot miss metal.

**Considered and dropped.**

- One outline, the hull, for the plan and the proof. The ring planner
  accepts the stock only where the footprint holds the air band round it.
  A hull that is wider than the sliced footprint fails that test, and the
  level then loses its air plan on each side, also on the sides where the
  two outlines agree.
- The exact silhouette of the stock (the union of the projected facets) as
  the proof. It keeps the entry in a notch of a stock that is not convex.
  `lead_in` needs one convex outline for its proof (a lead that goes
  straight out stands farther from each stock point), so the hull stays.
- More slices. Each number of slices misses a thinner feature.
- The same proof for the Adaptive plan's air entry (#1950). That entry
  still reads the sliced footprint only. It is the same hazard on a stock
  with a flange, and it is older than this PR. It is not changed here: the
  HSM plan starts its first pass in the air by its own plan, and the entry
  that it takes when the proof fails is not tested. Its own issue is
  #5681 (closed 2026-12-07, fixed on main).

**Cost.** On a stock that is not convex (an L shape), a ring start in the
notch is in the air, but inside the hull. That start now takes the entry
law of the tool. A closed ring is turned to a vertex with a proved lead
(`seat_in_air`); a spiral keeps its start and takes a ramp or a helix. A
prismatic convex stock (a box, a cylinder) is its own hull, and its paths do
not change: the kernel goldens and the air band tests are unchanged.

**Cost to change later.** Low. The outline is one field of `OpenStock`, set
in the Pocket3D arm of `generate.rs`. To use the exact silhouette, change
`pass_start_stock::hull` and the convexity rule of `lead_in`.

**Pinned by.** `pocket3d_stock_hull` (app): a stock with a flange between
two slices; `machining3d::pocket3d_side_reentry` (motion): a ring that is
entered after a hop goes down in the air, and one whose lead is not proved
goes through the plunge law.
