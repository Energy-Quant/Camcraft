# Impeller / material history (offline only)

This synthetic regression case uses the fork's `post`, the sibling HNC review
profile and `camcraft-sim`'s CL angle convention. It is **not** a native GUI
operation, a controller program, or a clearance verdict. Never remove `;@`.
No machine meshes or vendor files are needed.

From the repository root, in fish, choose a new output directory:

```fish
cargo build --locked -p camcraft-post --bin post
set -l out (mktemp -d)/wheel
python3 -B examples/hnc848d-review/impeller/capture.py target/debug/post "$out"
cargo run --locked --release -p camcraft-sim --example impeller -- "$out" 0.5
cargo test --locked --release -p camcraft-sim --example impeller
```

`wheel.py` describes a 9-blade wheel on a support at Z14, stock diameter
180 and height 66 mm. A single illustrative 6 mm ball mill profiles the blank
in layers, opens a **blind** central pocket, roughs nine channels, then makes
13 finishing passes per side. The contact offset leaves 0.12 mm allowance.
The pocket floor, root blends, rim, scallops and difficult areas can retain
material. No attempt is made to credit the target for uncut regions.

`capture.py` checks every XYZAC and feed against the review listing and
exports posted coordinates, plus separate phase labels. Only the first
above-stock position is rapid. The example consumes the posted coordinates,
not the phase labels. It interpolates XYZ and unwrapped AC synchronously.
The ball and finite cylindrical cutting region (22 mm total) are sampled
along each move at a maximum point travel of 0.4 cell per sample.
This is a discrete approximation, **not** a conservative verification.
There is no collision test for shank, holder, spindle, fixture or machine,
no force model, no validation of chip load or HNC interpolation. A zero
nominal overlap count cannot rule out gouges between samples.

The `grid-0.5` directory contains `report.json` with per-frame **increments**
in cells, not cumulative volumes. `field.bin` contains N little-endian u16
first-removal indices (0 outside stock, 65535 still present), then N bytes
of nominal membership for independent comparison. X is fastest, then Y,
then Z. Cell centres are `low + (index + 0.5) * pitch`. Stock remaining at
frame i is exactly `first_removal > i`. The target is never a cutting mask.
Use 0.75 for a coarser independent discretisation of the same posted path.
