## #7112 - A sketch mark's budget is measured from the top the program ahead left

**What was decided.** The stock judge of a sketch-sourced Engrave or Trace
still convicts each cutting move that stands more than the mark budget
under the raw stock. Each such `Gouge` is then re-read on the sure prior
grid (`PriorCell::sure`, #6224): the grid that the setup's earlier
operations surely left, each column an upper bound of its cell. A move is
acquitted only when, at every sub-step, its tip stands no more than the
budget (less `GOUGE_TOL`) under the HIGHEST column that the cutter's widest
cutting radius covers. The acquittal lives in `camcraft-sim`
(`verify::acquit_marks_by_prior`, next to the other prior acquittals). The
app only passes it to `mark_law::mark_surface_into` as a re-read of the
depth convictions (`prior_reread::acquit_marks`).

**Why.** The mark budget (Top - Bottom) is the depth the op asks for. On a
faced stock the raw top is gone, so that depth was read 0.5 mm (in the
issue, 0.020 in) too deep and a legal mark held the post. The acquittal is
conservative. It uses the highest material under the whole disc, the sure
grid, and the tip as the lowest point of the cutter. If no sure grid
exists, or if a move is posed, a number is not finite, or a disc covers no
column, the conviction stands. So a mark that is too deep under the stock
as it stands is still refused (pinned with no Face ahead, and with a Face
that leaves 0.3 mm over the model top). The floor (through) law and the
stack law are not changed, and neither is the part judge.

**Considered and dropped.**
- Measuring from the model top (`top_of_model`) in place of the stock top.
  The stock over the model may never have been cut, and then a mark that
  goes deep into raw stock would pass. Dropped as unsafe.
- Lowering the stock facets by the faced depth. A mesh cannot say where the
  Face op cut and where it did not. Dropped.
- Simulating the prior on every sketch mark. The grid is cut only when the
  raw-stock reading has convicted, as the dive acquittal does.

**Cost to change later.** Small. One function in the sim crate, a closure
parameter on `mark_surface_into`, and three lines in `generate.rs`. The
op's stamp already includes the program ahead (`drill_prior::reads_prior`:
every unposed op), so a changed Face regenerates the mark's verdict.
