# HNC-848-D / XYZAC offline review

Not NC. This is a user post, not a built-in machine or a verified controller
profile. Every output line starts with `;@ `. Never strip these prefixes.

From the repository root, with a new destination:

```sh
cargo build --locked -p camcraft-post --bin post
p=examples/hnc848d-review
target/debug/post --machine "$p/review.mch" "$p/hnc848d.cps" "$p/sample.cnc" sample.review.txt
cargo test --locked -p camcraft-post --test script_rotary hnc_review::
```

The input is a CamCraft intermediate stream, not G-code. The fork exposes
`machine.controllerRtcp` separately from inferred tilt and passes the
physical slide strokes in mm. Older hosts lacking those facts refuse.
An explicit `true` in this sample is a modeling assumption, not proof that
the option exists, is enabled or is calibrated on a particular machine.

For each work offset the model assumes its origin on the C face centre at
home, the A pivot 80 mm above it, tool-positive angles, and constant tool
length. Use one tool per review: changes of tool number or diameter are refused.
Each work offset accumulates both programmed tip spans and transformed
slide bounds across sections. Within a section the post also bounds each
move, including a rapid, assuming the emitted tip coordinates and unwrapped
A/C angles vary linearly together. It does not join separate sections. C
rotates first, then A. The listing keeps the untransformed RTCP coordinates.
A move with no rotary words holds the preceding pose within a section;
explicit zeros are not omitted. B is virtual. C travel is enforced even
with rollover; without a range, explicit rollover is required. The viewer
limit of +/-360000 degrees is not a controller limit.

This does not prove the absolute preset, actual controller interpolation,
fixture clearance, tool changes, PLC sequences or safe retract. It does not
relax project-level index swing or first-traverse checks. Machine dimensions
are nominal ([KAMI](https://kami-stanki.ru/catalog/5_ti_osevye_obrabatyvayushchie_tsentry/frezernyy_obrabatyvayushchiy_tsentr_ironmac_imu_5x_400_pro/));
RTCP words follow [HNC-8 programming manual V2.42, chapter 15](https://www.cemtek.com.tr/site/o/53711/2024/10/HNC8-CNC-System-Programming-Manual-5-Axis-V2-42.pdf?2726496=).

## Peak between records

`sweep.cnc` is a synthetic counterexample, not a setup or a cutting trial.
The fork at `56a737dd8` checked endpoints and returned a listing. With
X = 225 mm, Y = 0, Z = 80 mm and A = 8 degrees, slide Y equals
`-X cos(A) sin(C)` up to a constant. The commanded C angles are 80, 0
and -150 degrees. The peak at -90 degrees lies 60% through the last move:
checking even the midpoint misses the 440 mm stroke violation.

The Rust helper `__acSweep` returns a conservative enclosure. For a unit
move parameter let `w` be total absolute A and C change in radians, `d`
the tip chord length and `r` the larger end distance to the pivot. The
second derivative norm is bounded by `M = r*w*w + 2*w*d`. Each of `n`
subintervals therefore needs at most `M/(8*n*n)` mm of chord allowance.
For a turn the code targets 0.001 mm per side plus a numerical allowance;
near a limit it may refuse rather than certify a marginal span. It also
refuses if 4096 subdivisions would not suffice. This is a travel screen,
not collision detection or proof of a coordinated rapid on the HNC.

Run `python3 examples/hnc848d-review/compare_sweep.py BEFORE AFTER` with
one directory per version, each containing `post` and its matching
`hnc848d.cps` (baseline `56a737dd8` first). Add `--json` to capture the
results. The script checks the analytical Y span against the diagnostic,
requires no output on refusal and compares the X220 control listings
byte for byte. It uses temporary files only.
