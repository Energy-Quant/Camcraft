## #5450 - The lead room test is exact chord by chord, like the corner loops

**What was decided:** `sheet::lead::clear` (the room test of a lead) now tests each chord of the sampled polyline against the forbidden region exactly. It calls `corner_room::run_clear`, the test that the corner loops use since #5068. Before, it tested the sample points only (9 points on a straight lead, 17 on a quarter-arc lead). A thin neighbour between two samples was never seen, so the lead passed over it with no refusal and no note. A straight 10 mm lead has a sample spacing of 1.25 mm, so a neighbour of 0.14 mm could lie between two samples at every shortened try.

The change reaches each caller of `clear`: `lead` (plasma, waterjet and laser leads), the small-hole lead-in in `plasma/emit.rs`, the pierce line in `sheet/start.rs` and the centre point checks. All of them pass a polyline, or a single point (which `run_clear` treats as before). A lead that crosses a neighbour is now shortened by the existing halving, then refused by name when no try has room.

**Why:** The issue (#5450) asked that the room test find each overlap of the kerf with a neighbour at any kerf width. #5457 fixed the kerf law and the corner loops got the exact chord test in #5068. The leads were the part that kept the fixed-sample test ("by reading, the leads use the same step", issue text). The pins `lead_tests.rs` were red before the change (a 0.14 mm strip passed a straight lead with no note; a 0.04 mm square at the middle of an arc chord passed the full arc) and are green after it.

**Considered and dropped:**
- A finer sample step for leads. A step never closes the class: a thinner neighbour fits between any two samples.
- A separate exact test inside `lead`. `run_clear` already exists, is pinned, and has the refusals for non-finite points. Two copies would drift.
- Testing the true arc of an arc lead instead of its chords. The chords are sized so that the arc stands no more than `FIT_TOL` (0.005 mm) off them, as the corner loops and the kerf law do. A fixed count of 16 chords was 0.03 mm off a 40 mm lead. An arc that needs more than `MAX_SAMPLES` chords is not clear.

**Cost to change later:** Low. `clear` is one line that calls `run_clear`.

**Known consequence:** A lead that only grazed a neighbour between samples before is now shortened or refused. A lead along an edge of the forbidden region (touching it) stays clear, as for the corner loops.
