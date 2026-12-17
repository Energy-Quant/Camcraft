## #7272 - The spiral's chord cap guards each revolution, not the whole wind

**Decided.** In the Rotary Flow continuous spiral (`spiral_band`,
`crates/motion/src/multiaxis/rotary_flow_spiral.rs`), each revolution and
each seam crossing walks against its own `CHORD_CAP` (16384 stations), as
one pass of the pass family does. Each walk writes into a fresh record
(`own_budget`), and `append_walk` appends its stations to the band in the
walk's order and carries its depth-cap flag. `CHORD_CAP`, `Walk::flatten`
and the refusal text do not change. A wind that fit the old one-budget cap
gives the same stations, bit for bit.

**Why.** The continuous spiral (#5584) joined every revolution into one
output, so the per-pass cap bounded revolutions x stations per revolution.
A normal 0.05 mm finishing tolerance on a 20 mm round bar (50 revolutions of
about 333 stations) was refused with "the picks or the tolerance are wrong",
which was not the cause. The same band with Link style Lift generates.

**No whole-band station limit.** The issue proposed an optional memory
guard (for example 1<<20 stations). It is not added:
- The revolutions come from `pass_count` (`rotary_flow_set.rs`), which
  refuses more than `MAX_PASSES` (4096) by name. Thus the spiral's worst
  case is now the pass family's worst case at the same stepover: at most
  4096 walks of at most `CHORD_CAP` stations each, plus the seam crossings.
- A smaller band limit refuses a spiral that Lift generates on the same
  band and stepover. That is the same mismatch that this issue reports.
- The pass family has no such limit. A memory limit for the whole
  operation belongs to both families, in its own issue, if a reading shows
  the need.

**Refusal text not changed.** The issue proposed a refusal that names the
revolution and the largest tolerance that fits. With a per-revolution
budget, the cap now stops only a runaway walk of one revolution, as for one
pass. Then "the picks or the tolerance are wrong for this band" is true
again. The text and the `Walk` literal stay as on main, so the change does
not overlap the lines that the #7169 work changes in the same walkers.

**Dropped.**
- Raise `CHORD_CAP`: it is the pass family's limit too, and a larger number
  only moves the refusal to a finer tolerance.
- Scale the cap by the revolution count in `Walk::flatten`: that changes
  `rotary_flow_pass.rs`, which the pass family and Rotary Guided share.

**Cost to change later.** Small. A band-wide limit is one check in
`append_walk`. A revolution-naming refusal is a per-revolution `what` text
in the `Walk` literal.
