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
It screens the span of the programmed tip and of the transformed
endpoints in each slide direction, including rapids across sections. C
rotates first, then A. The listing keeps the untransformed RTCP coordinates.
A move with no rotary words holds the preceding pose within a section;
explicit zeros are not omitted. B is virtual. C travel is enforced even
with rollover; without a range, explicit rollover is required. The viewer
limit of +/-360000 degrees is not a controller limit.

This does not prove the absolute preset, interpolation between records,
fixture clearance, tool changes, PLC sequences or safe retract. It does not
relax project-level index swing or first-traverse checks. Machine dimensions
are nominal ([KAMI](https://kami-stanki.ru/catalog/5_ti_osevye_obrabatyvayushchie_tsentry/frezernyy_obrabatyvayushchiy_tsentr_ironmac_imu_5x_400_pro/));
RTCP words follow [HNC-8 programming manual V2.42, chapter 15](https://www.cemtek.com.tr/site/o/53711/2024/10/HNC8-CNC-System-Programming-Manual-5-Axis-V2-42.pdf?2726496=).
