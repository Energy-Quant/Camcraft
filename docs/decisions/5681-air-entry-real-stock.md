## #5681 - The Adaptive air entry reads the stock's whole silhouette; the post gate convicts a descent into thin stock

**What was decided.**

1. The whole-model Adaptive 3D Pocket plans its air start and proves its
   air entry (`hsm::air_start`, `hsm::air_at`) against the stock's whole
   XY silhouette, not against the 16-slice footprint alone. The app makes
   the silhouette (`operation::air_stock::silhouette`): the shadow of all
   down-facing stock faces (`slice::shadow_above` under the stock's lowest
   point), united with the footprint. If the shadow cannot be made, the
   stock's bounding rectangle stands in. The rectangle is never smaller
   than the stock, so the proof fails safe. Where the footprint misses
   nothing (a box, a cylinder, any prism stock: the difference is under
   a micron wide), the footprint stays as it was. The air plans of those
   stocks are byte-identical.
2. Where the footprint misses a thin feature (a flange, a skirt), the air
   start is no longer proved there. The level takes the tool's own entry
   law: the plunge law refuses a face mill by name (`CENTER_CUT_REFUSAL`),
   or the helix or ramp is used. A level that the silhouette shows to be
   in the air keeps the air entry.
3. The verifier gets law (d4) (`sim::verify::thin_stock`). The 3D Pocket's
   post gate names the stock that the footprint misses
   (`VerifyContext::thin_stock`: the stock mesh, silhouette less
   footprint, and the tool's `center_cutting`). In that zone, (d4) reads
   the real stock along vertical lines through the tool disc (winding
   rule), less what the earlier cuts cleared (`Rest::surface_before`).
   Two cases are convicted and hold the post:
   - a rapid that goes down into the stock (`RapidInStock`);
   - a feed plunge of a tool that is not centre-cutting
     (`CenterCutPlunge`, a new warning variant).

   Metal is counted where the winding count is not zero (nonzero rule).
   A stock mesh turned inside out (every facet reversed) still reads as
   metal, and a line whose count does not close fails closed.
4. A cache stamp salt, `thin-stock-air-5681`. It applies to a 3D Pocket
   on a stock read from a model (not a box or a cylinder). Generator
   output and the stored verify verdicts change for those ops, so a cache
   saved before this PR reads Stale after a load, and the post refuses it
   until the op is generated again. A box or cylinder stock keeps its
   stamp. This is the scoped pattern of #5609 and #3452. It is not a
   `GENERATOR_OUTPUT_VERSION` bump: open PR #5789 already takes that
   from 3 to 4, and a scoped salt churns only the affected caches.

**Why.** The Prime Directive: the air flag skips the plunge law, so the
proof behind it must not miss metal. The footprint samples 16 Z planes. A
1 mm feature between two planes is absent from it. Both probes of the
issue reproduced on `main` f4041c397. On the flange, the descent at
(20, -25.005) goes to Z 30, through the flange. On the skirt, the descent
at (15, -20.005) goes to Z 20.3, through the skirt. The shadow of the
down-facing faces is exact for a closed solid, so no thin feature can
pass it.

**Considered and dropped.**

- *Raise `FOOTPRINT_SAMPLES` or make `slice::project` exact for every
  reader.* Each kind's region, verify footprint and stock band would
  change. That is a much wider diff, and every kind's output could move.
  This issue changes only the air proof and adds a new law.
- *Plumb the stock mesh into the motion crate and prove each entry
  there.* This would change the `ladder` and `plan_level` signatures,
  which the open PR #5631 rewrites (`OpenStock`). The app-side outline
  gives the same proof and leaves those signatures alone.
- *Wait for #5631's convex hull.* The hull is a superset, so it is safe,
  but it is not on `main`. The silhouette is tighter, and it keeps the air
  entry on a non-convex stock wherever the stock really is in the air.
- *Reuse `PlungeIntoStock` for the face-mill plunge.* That warning is
  advisory (a user's selected Plunge, which a centre-cutting tool can
  make). A face mill plunging into metal must hold the post, so it gets
  its own blocking variant.

**What it costs on a thin-stock part.** The silhouette is a prism: a
thin feature reads as stock at every height. Where it stands within
reach of the level's area, the air plan no longer sees air there. On
both probes the level is then planned from an entry bore, and the face
mill takes its named entry law. This happens at every level, including
the levels above the flange. The output is safe but slower and more
heavily loaded than an air plan. A stock whose thin feature stands
outside the cutter's reach keeps the same air plan, because
reach ∩ silhouette equals reach ∩ footprint.

- *Per-level proof (the stock material above each level,
  `slice::material_overhead`).* This is exact, and it keeps the air
  entry on the levels above a flange. It needs the level's Z in the air
  proof, which means changing `ladder.rs` and the `plan_level`
  signature. Those are the lines that PR #5631 rewrites. It is dropped
  here as the follow-up to make after #5631 merges (its
  `OpenStock::clear` is the natural carrier).

**Scope left open.**
- (d4) is wired for the 3D Pocket's post gate only, in the untilted
  frame, and it reads only the zone that the footprint misses. A
  face-mill plunge inside the footprint is still judged by the motion
  crate's plunge law alone.
- (d4) judges vertical moves only. A sideways or angled rapid through
  the missed zone is not convicted (probes P2 and P3 of the pre-review).
  The 3D Pocket links rapid at the retract or clearance height, so it is
  not known to emit such a rapid. A steep straight feed ramp of a face
  mill into the thin stock (P5) is not convicted either; it is the
  motion entry law's domain.
- The Adaptive plan region still reads the sliced footprint
  (`open_footprint`). The plan can feed sideways through a flange in the
  air band as if it were air. That makes the load model wrong there, but
  it is not a gouge.
- 2D Pocket and 2D Offset with "Pass starts at" Outside read the same
  16-slice footprint for their air entry (`pass_start_stock::footprint`,
  `machining2d::air_entry::AirRoom`). The same hazard is suspected there,
  from code reading and not probed. It is filed as #5821, which asks for
  a repro first. Other kinds on a model stock do not name a thin stock
  for (d4) yet.

**Cost to change later.** Small. `air_stock` is one app module and (d4)
is one sim module behind an optional context field (`None` keeps every
verdict byte-identical). `CenterCutPlunge` is a new variant in the cached
warning file format: renaming it later needs a serde alias.
