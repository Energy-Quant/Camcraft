## #3281 - A coarse model never widens the wire taper tolerance; an unknown model is refused in words

**What was decided.** The verify tolerance of a constant-taper Wire
Contour (`taper_chord` in `crates/app/src/operation/wire_verify.rs`) is
the importer's chord promise (`CHORD_CAP`, 0.005 mm), whatever chord a
reduced-fidelity source model records. A source model of unknown fidelity
(the sentinel chord `UNKNOWN_MM`) is refused by the wire laws with the
words of the unknown-fidelity note (`mesh_open::unknown_note`), never with
the sentinel as a number.

**Why.** The rule of #864: a coarse model makes a check stricter, never
looser. The old fold took the largest chord of the source models, so a
coarse model widened the kerf law's budget. Today the post refuses each
wire operation on a reduced-fidelity model (`fidelity_law.rs`), so no wrong
program came out. But the change that allows wire operations on such
models would have let a gouge or an undercut up to the coarse chord pass.
A pin shows it: on a cone marked at a 0.05 mm chord, the old code let the
0.022 mm undercut of a 5.3 degree taper pass the kerf law.

**Considered and dropped.**
- Read the coarse chord and refuse the cut when it is coarser than the
  promise. Dropped: the fidelity law already refuses such a model at the
  post by name; a second refusal here would say the same thing twice.
  Keeping the strict tolerance gives a correct verdict line and stays
  strict when the fidelity law later allows wire operations.
- Read the setup stock as the post-time refusal does. Dropped: with no
  widening, no model or stock chord enters the tolerance; the stock's
  fidelity stays with the fidelity law.
- Change `arc_chord` (#3215) too. It adds the judged material's excess to
  the promise for read-back arcs of a vertical cut, which also grows on a
  coarse model. Not in this issue: it matches the chord the generator
  bounded the arcs by, and the post refuses those models. Noted in the PR.

**Cost to change later.** One function. A coarse model that must be judged
under its own chord would need a law that gives that chord to the kerf law
only for the heights between the two sections, with a new pin.
