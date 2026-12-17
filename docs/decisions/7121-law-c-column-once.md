## #7121 - the shank and holder law reads a sample's column once (partial)

**Decided.**
- Law (c) (`verify/sample_batch.rs`) walks the cut column of a boundary
  sample one time for each plane, at the first disc that holds the sample
  (`Rest::surface_steps`). Each disc reads that column at its own place in
  the cut order (`Steps::before`). Before, each disc walked it again.
- The 2D entry search (`machining2d/cross_prior.rs`) leaves an earlier move
  whose box is apart from the candidate's box before it cuts the arc into
  chords.
- Both changes give the same answers. No limit, no budget and no new refusal.
- This does not close the issue. The pull request says `Refs #7121`.

**Why.** The time of the reported case is in law (c), not in the planner. On
one engraved letter (3,920 facets, 20 levels, 0.794 mm end mill, flute 2.38 mm,
depth 2.54 mm) law (c) took 51.7 s of 55 s, with 219 million pair tests.

**What remains.** The law scans the wall samples of the model again for each
different cut height. A helix entry gives almost each move its own height. The
same letter with a finer mesh (9,808 facets) has 93,118 heights at about 78 ms
each: about 2 hours by calculation. No build answered in 280 s. After the first
plane, no disc that the counters watched changed its reading. The walls are
upright, so the outline is the same at each height, but the section's vertices
are not, and the samples come from the vertices.

**Dropped.**
- To leave out the samples that the plane before gave: the samples of two
  planes are not the same bits, so it removed nothing (measured).
- One sample set for all the planes of an upright wall. #3831 keeps one
  section for each plane here because no proof says that one set covers the
  samples of the others. To change that can remove a finding of a safety law,
  so it needs its own decision and its own proof.
- A time limit or a move limit that refuses the operation: it hides the cost
  and refuses programs that are correct.
- The disc index (`disc_index.rs`): #7105 changes it. The two changes merge
  cleanly and the findings are the same.

**Cost to change.** Low. Each change is in one function.
