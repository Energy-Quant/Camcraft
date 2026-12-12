## #6037 - Rotary Flow: the lateral tool shift and its frame

**What was decided**

1. **The sign of "front".** The shift `d` moves the ball centre along
   `n = dir x u`, where `dir` is the stated rotation axis and `u` the
   station radial (the unit vector from the axis toward the tool). On a
   vertical-tool 4th axis about +X, the radial under the tool is +Z, so
   `n = X x Z = -Y`: a positive shift is machine -Y. That is the front of a
   standard vertical mill (the operator side). A negative shift is the back
   (+Y). The UI hint and the engine doc say this.
2. **The whole station frame shifts.** The one station law
   (`rotary_flow_frame::station`) adds `d·n(th)`, and its inverse `cyl_of`
   reads `(rho, d)` back as a rotation by `th`. The radial drop ray, the
   push-out, the ramp, the emitter (open, plunge, retract, link, exit) and
   the poses all read that one frame. The tool axis stays parallel to the
   station radial `u(th)` (not the radial through the shifted centre), so
   on the machine the spindle keeps its line and the ball sits beside the
   part axis.
3. **The radius that each height law and the readout use.** The clearance
   and retract heights are the RADIAL COMPONENT of the ball centre along
   the tool axis (the `rho` of the station). On a vertical-tool 4th axis
   that is the height of the ball centre above the axis plane. The readout
   shows that same number, as before. The true distance of the centre from
   the axis is `hypot(h, d) >= h`, so the clearance refusal ("does not
   clear the work's radius plus the ball") reads the smaller number and
   stays safe. The index chords between stations use the true circle
   `hypot(cyl, d)`.
4. **Reach refusals, by name.** `|d| >= rho_mesh + r` refuses at the door
   ("the band is out of reach"). `|d| >= rho + r` at a flow or seam
   station (the band's carried radius at that station) refuses at the
   station's own spot. No path is made up in the air beside the band.
5. **A shift needs a stated axis.** A fitted axis has no stated direction,
   so it has no front or back. Generation refuses a non-zero shift without
   a stated axis (the operation's own or the machine's rotary).
6. **d = 0 is bit for bit.** Each function of the frame takes the old
   expression when `d == 0.0`, the file omits the key at 0 (serde-default
   `Option<f64>`, no version step), and the edit hash adds no bytes at 0.
   The Lift digest `the_lift_link_is_the_program_the_kernel_rode_before_spirals`
   does not move.

**Why**

The machinist's word for the shift is "front/back of the axis". `dir x u`
is the one frame that the tree can state without new inputs, and for the
common A axis it gives the operator side for `+`. The radial component is
the number that a machinist reads as "Z above the axis" on such a machine,
and it keeps the existing height law and its readout unchanged.

**Dropped**

- Shift only the drop ray: the stations, the push-out and the emitter read
  the axis too, so the emitted moves would not move (the #5585 analysis).
- Read the heights as the true centre distance `hypot(h, d)`: it changes
  the readout of every shifted program and makes the clearance check
  depend on the shift. The radial component is the safe, smaller number.
- Pose the tool along the radial through the shifted centre: the post would
  rotate the shift away, and the contact would stay on the tip.
- Allow a shift on a fitted axis with the fit's sign: the sign of a fitted
  direction is not a user statement, so "front" could flip.

**Cost of a change later**

The sign is one expression in `rotary_flow_frame.rs` and one in
`radial_drop.rs`; a flip changes the meaning of saved non-zero shifts, so it
would need a file note. Rotary Parallel (#6038) reuses the parameter
plumbing (engine field, file key, hash, door, UI row, MCP route).
