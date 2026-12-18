## #7441 - What a later operation may count on after an earlier tool

**Decided.** One function (`rest::credit::of`) says which column an earlier
operation surely removed, including its radius, height above the tool tip,
and whether its bottom is flat. Every reader of the program ahead gets its
numbers from it. The match on the tool kind is exhaustive, so a new kind
requires a credit decision to compile.

| Kind | Credit |
|---|---|
| End mills, chamfer mill, twist drill, flat drill, spot drill, boring bar, lathe inserts, waterjet, laser | As before: the diameter, with the ball, corner, cone or nose at the bottom |
| Counterbore, no pilot | The diameter down to the cutting face (the tip) |
| Counterbore with a pilot | The diameter down to the flat cutting face. The starter bore supplies the credit below it |
| Reamer with a lead | The diameter down to the flat plane above the lead chamfer |
| Tap, thread mills | The core of the thread (`thread_op::sim_radius`, as the stock simulation reads it) |
| T-slot, keyseat, dovetail, lollipop | Nothing |
| Center drill, form mill, probe, torch, electrode, wire | Nothing |

**Why.**

- A pilot does not cut. It runs in a bore that an earlier operation made
  (generation refuses it otherwise), and that bore has its own credit. A
  credit for the pilot could only exceed the bore.
- An undercut head cuts under a roof. The column grid removes everything above
  a tool, so any credit for the head removes a lip that stands. The neck's slot
  has the credit of the operation that cut it.
- The pre-drilled reader keeps a raised flat face at its own depth, including
  when a pointed drill cuts deeper at the same diameter. The pointed cut keeps
  the depth limit from its cone.
- Too little credit costs an air cut or a refusal. Too much credit is a rapid
  into solid.

**Old files.** The rest digest records the credited radius, the raised end and
its flat shape, and whether a tool earns credit. Each operation that reads the
program ahead keeps that digest in its stamp. A saved path with the old
counterbore credit opens as stale. Posting refuses it, and generation checks
the cut again with the current credit.

**Dropped.**

- A second pass for the pilot, as the stock simulation sweeps it: see above.
- Credit for the lead chamfer below the reamer's flat plane. The starter bore
  supplies the credit below that plane.

**R plane limit.** The R plane law reads the widest body of the tool over
the hole, one grid cell wider. Thus a drill of exactly the bore's diameter gets
the counterbore's face as its lowest R plane, and a plain re-drilled hole gets
the stock top. A narrower drill gets the low R plane.

On `main` (`e81f0673b`), after a D3 drill to Z5, a second D3 drill to Z4 was
refused at R9 and generated at R20, the stock top.

**Cost to change later.** Low: one match arm for each kind.
