## #5771 - The envelope law's gouge gate carries no lattice term

**What was decided.** In `crates/sim/src/verify/finish.rs` the gouge half of
the finish-envelope verdict is judged against the tolerance alone
(`cx.tightened(tol) + 1e-9`, the #864 mesh-accuracy tightening kept). The
sagitta of one lattice cell, `cell^2 / (2r)`, stays in the gate of the
sampled readings only (rest and scallop), under the names `sampling_floor`
and `sampled_gate`.

**Why.** `stock_sim::envelope_scan` reads the gouge as the exact distance of
each model triangle to each ball centre (`facet_gouge`); the lattice only
bins the triangles. The cell grows with the span of the part (`span / 1023`
once that passes `r / 8`), so the old gate let a wide part hide a deeper
gouge at the same tolerance: on a 490 mm span with a 0.5 mm ball and a
0.01 mm tolerance the gate was about 0.239 mm, and a measured 0.20 mm gouge
was silent. An allowance belongs to a measurement that has that error. The
gouge reading has none of it.

**Considered and dropped.**
- Cap the cell term of the gouge gate (for example at the tolerance). It
  still allows a gouge that the measurement resolved, and it has no source
  in the measurement.
- Refuse the scan when the cell passes `r / 8`. That is a change to the
  sampled readings (rest, scallop) and to the size limit of the scan; it is
  outside this issue (#2846 covers a stock-grid limit).
- Take the term out of the rest and scallop gates too. Those readings are
  taken at lattice points, so their floor is honest and stays.

**Effect on readings.** The gouge gate also gets tighter on a narrow part:
at the `r / 8` cell the term was `r / 128` (0.0039 mm for a 0.5 mm ball,
0.047 mm for a 6 mm ball). A path that sat between the tolerance and
tolerance plus that term now reports `Warning::Envelope`. The verdict is
stricter, never looser.

One existing test pinned the old gate and moved with the law:
`model_excess::the_envelope_laws_gouge_half_answers_to_the_tolerance_less_the_excess`
(#864, #904) built its depths from `FINISH + cell^2 / 6`, so it asserted
that a 0.0694 mm gouge is silent at a 0.05 mm tolerance. Its gate is now
`FINISH`; each assert of the test keeps its meaning (silent 0.004 mm inside
the gate, convicted with a 0.007 mm excess, silent 0.009 mm inside).

**Cost to change later.** One line in `finish.rs`; the pins in
`crates/sim/tests/gouge_laws/envelope_gouge_span.rs` name the law.
