## #4990 - Cut, simulate and check a piloted counterbore

**Decided.** A Z hole cycle cuts with a piloted counterbore.

- The stated depth (Bottom) is the depth of the cutting face. The cycle's Z (the tip) is one pilot length deeper. The posted G82 names the tip.
- The cycle refuses by name: a pilot wider than the hole, and a pilot whose tip would pass the floor of a blind hole.
- Generation refuses by name a hole with no pilot bore ahead. The pilot's circle must be air down to the tip in the raw stock, or in the stock that the setup's earlier operations leave. This is the same reading as the tap's law of #5180. The two laws now share one reader (`operation::bore_ahead`).
- The verifier's cutter (`verify::Cutter`) has a pilot. Its atoms are the pilot cylinder from the tip, then the cutting face cylinder. The face's bottom gets the tip's allowance (`Atom::seat`), because the face stands on the counterbore floor. The region tangency law reads an axial move at the pilot's radius against the declared hole. The solid law still judges the face against the part.
- The document's stock simulation sweeps two flat atoms: the cutting face one pilot length above the tip, and the pilot at the tip. A flat atom removes the column above its bottom, so the two together remove exactly the stepped solid. Playback shows the operation as these two passes.
- The NC program simulation reads the same stepped cutter. Its moves already run at the tip (the G82's Z). Each section keeps one plan entry and one rapid check. The section's judged `Cutter` carries the pilot, and the stock cut (`verify::nc_rapids`) sweeps the pilot at the tip and the face one pilot length above it. The checks read the pilot atom as generation does. The grid cell reads the pilot's radius. Playback splits the section as the document's playback does.

**Why.** The issue's rules: the stated depth is the cutting face's, and a pilot is not a cutting edge. The two flat atoms reuse each reader of the plan (column verdict, field view, playback, rest grids) without a new atom kind.

**Dropped.**

- A stepped atom in each stock engine: more code in every reader of the plan, for the same result.
- A pilot on a cross (radial) hole: it is still refused by name. That chain has no face depth and no pilot bore check yet.

**Cost to change later.** Low. The pilot is one field of `Cutter`, one function in `stock_sim_plan` and one in `nc_rapids`. A stepped atom could replace the two passes without a change to the cycle or to the refusals.
