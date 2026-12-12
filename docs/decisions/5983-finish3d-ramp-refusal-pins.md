## #5983 - Red main after #5757: two finish tests still expected the old ramp fallback

**What was decided:** The fix updates the two app tests, not the code. #5757 refuses a 3D Finish when a ring entry ramp that it requested is refused (`refused_waterline_entry.rs`). Two tests in other files were not updated in #5757 and still expected a toolpath:

- `area_controls.rs`, the clipped Parallel finish with a non-centre-cutting ball. The forced ramp retry asks for a waterline ring ramp on the slab's vertical walls. The contact normal there is horizontal, so the ramp is refused, and the finish is refused by name. The test now pins that refusal with the waterlines on. It pins the old row re-entry ramps with the waterlines off, where no ring ramp is asked for. The "too small a piece" refusal is unchanged.
- `finish3d_direction.rs`, the angle-independence test of the non-parallel patterns. Ramp forces ring entry ramps, and the wedge's vertical walls refuse them. The test now requires the same named refusal at both angles for Ramp, and the same moves at both angles for the other patterns.

**Why:** The new refusal is the documented intent of #5757. Its decision file says that the Ramp pattern on vertical walls now receives the named refusal, and its pin `a_refused_ramp_on_the_forced_retry_of_a_non_centre_cutting_tool_is_refused_by_name` covers the non-centre-cutting retry. A code change that let these paths through would weaken that pin and the Prime Directive (an unproved straight plunge into remaining stock).

**Considered and dropped:** Relaxing the guard for a non-centre-cutting tool whose stock reading (top and XY footprint) proves the plunge column clear. #5757 judged that reading insufficient. A change of that judgement needs its own geometry proof and review, not a red-main fix.

**Cost to change later:** Low. When a certified ring entry (from air or along the pass) replaces the refusal, these two tests go back to expecting a toolpath for Ramp and for the waterline-on clipped finish.

**Known consequence:** Ramp, and a finish with waterlines and ring entry ramps, refuse on parts with vertical walls until such a certified entry exists.
