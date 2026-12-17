# 7460 - red main: shared_face_bodies reads the new envelope text

- **Chosen:** fix the test, not the product. `shared_face_bodies.rs` now
  reads the gouge depth from both finish-envelope text forms through one
  helper, `envelope_gouge_mm`. The rest-only form of #7088 (merged in train
  #7448 by #7399) puts the gouge after the rest, in brackets:
  `finish envelope: 4.0000 mm rest left at X-4.062 Y-2.438 (gouge 0.0050 mm,
  inside tolerance)`. The old parser took the first number before
  ` mm gouge`, found none, and read infinity.
- **Why:** the reading did not change: gouge 0.0050 mm, inside the 0.01 mm
  check, as before the train. Only the words moved. The check stays as
  strict as it was: an unknown text form still reads as infinite and fails.
- **Dropped:** a text change in `crates/sim/src/verify/warning_text.rs`
  back to the gouge-first form. #7088 chose the rest-first form on purpose
  (the XY-nearest move can stand far above the rest point), and it was
  reviewed.
- **Dropped:** a structured gouge field in the MCP finding. That is a
  product change and does not belong in a red-main fix.
