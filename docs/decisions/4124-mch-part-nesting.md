## #4124 - Shipped machine files nest the head under the axes that move it

**What was decided.** 39 of the 60 shipped file-form `.mch` files that
stated the `head` part beside the axes are re-nested as the machine
moves. The other 21 stay as they were and are named as open, with the
reason, in `crates/post/tests/post_engine/machine_sides.rs` (`OPEN`).
Only the nesting of `kinematics.default.parts` changes: each part keeps
its `id`, its keys and its numbers, and no part is added.

The count at filing was 41 of 50; on `main` at `cd644fa6b` it is 60 of
71 (one file is in the mirror form, ten already nested the head;
`linuxcnc-4axis` came after the work began).

**The structure of each machine, and where it is from.** No vendor text
or drawing is copied; each row is a fact about which member moves.

| Files | Tree | Source |
|---|---|---|
| `vmc` | `base -> Y -> X`, `base -> Z -> head` | The machine class that the model name states (a vertical machining centre of the C-frame form: the table rides X on the Y saddle, the head rides Z on the column; machine-tool handbooks). |
| `haas-vf2`, `haas-vf2ss`, `haas-vf2ssyt`, `haas-vf7-classic`, `haas-mini-mill`, `haas-dm1`, `haas-dt1` | the same | The same machine class. The maker's axis-motion service pages exist but could not be read (the site refused the request), so the class is the source. |
| `haas-vf2-hrt210` | the same, and `X -> A` | The same; the file's own description states that the HRT210 is bolted to the table. |
| `tormach-pcnc440` | C-frame | Tormach PCNC 440 operator manual (UM10372), section 4.3.1: the table moves for X and Y. |
| `tormach-1100m` | C-frame | Tormach 1100M operator manual (UM10540): the table moves for X and Y, the spindle head for Z. |
| `tormach-1500mx` | C-frame | Tormach knowledge base, 1500MX, "Verify the installation": the table moves for X and Y, the spindle head for Z. |
| `tormach-pcnc770`, `-pcnc770-s3`, `-pcnc1100-s1/-s2/-s3`, `-770m`, `-770m-plus`, `-770mx`, `-770mx-ml`, `-1100m-plus`, `-1100mx` | C-frame | The same family of bed mills as the three rows above (one layout: X-Y saddle under the table, head on the column). Not each manual was opened. |
| `tormach-770mx-microarc4`, `-microarc4-right` | C-frame, and `X -> A` | The 770MX row; the file's own description states that the unit stands on the table. |
| `tormach-24r` | `base -> Y -> X -> Z -> head` | Tormach knowledge base, 24R, "Verify the installation": the gantry moves along the table for Y, the spindle moves across it for X, the spindle head moves for Z. |
| `tormach-1300pl` | the same (the torch is the head) | Tormach knowledge base, 1300PL, "Verify the installation", and manual UM10720 sections 10.7-10.10: gantry on Y, torch carriage on X, torch lifter on Z. |
| `tormach-xstech` | `base -> Y`, `base -> X -> Z -> head` | Tormach knowledge base, xsTECH exploded view and parts key: the working table is on the Y rail set; the X rail set spans the fixed side plates. |
| `inventables-x-carve-1000` | moving gantry | Inventables X-Carve assembly guide, gantry step: the X rail bolts to the Y plates that ride the Y rails. |
| `inventables-x-carve-pro-4x2`, `-4x4` | moving gantry | Inventables X-Carve Pro assembly, step 6: the gantry bolts to the Y carriages. |
| `carbide3d-shapeoko-5-pro-2x2`, `-4x2`, `-4x4` | moving gantry | Carbide 3D Shapeoko 5 Pro assembly guide (Y-left and Y-right assemblies on the base frame, the X gantry on them, then Z). Read through a search summary: the PDF did not open. |
| `sienci-altmill-2x4`, `-4x4`, `-4x8` | moving gantry | Sienci Labs' design notes and assembly pages for the AltMill ("moving gantry", two Y motors). |
| `ooznest-workbee-1000x1500` | moving gantry | Ooznest WorkBee assembly manual, section 2.6 (the X gantry rides the Y extrusions of the base). |
| `grbl-laser` | `base -> Y -> X -> head` | The file's own part ids (`gantry`, `carriage`): a flying-optics gantry. It has no Z. |

**Why.** `MachineTree` names an axis as moving the tool only when a
`head` is below it. With the head beside the axes each axis read as
moving the table, so the generated model of `camcraft-sim check` put each
slide on the work side: a mill that states no spindle body had no steel
on the spindle side and was "not judged". Nested, the Z slide of a mill
(and the gantry of a router) is on the spindle side and is judged.

**The 21 files that are not done.**

- `lathe`, `tormach-8l`, `tormach-15l-slant-pro`, `tormach-15lx-slant-pro`:
  the structure is known (the slides move the tool; the Tormach manuals
  UM10753 and UM10225 say so). But the `head` of a lathe file is the work
  spindle (`Machine.spindles` counts it), and the headstock is fixed to
  the bed. Nesting it under the slides would state a false machine. The
  reader's rule cannot name a lathe slide as moving the tool; that is a
  change of the reader (a rule by `general.kind`, or a part for the
  turret), not of the files. `millturn.mch` has the same fault the other
  way: its C carries the work spindle and reads as moving the tool.
- `grbl-3axis`, `grblhal-3axis`, `linuxcnc-3axis`, `linuxcnc-4axis`,
  `tinyg-3axis`: controller profiles. They name no machine.
- `fluidnc-3040`: a generic class that is built both ways.
- `g-edm`: a template; each build is different.
- `makera-carvera`, `makera-carvera-air`, `makera-z1`, `makera-z1-pro`: no
  maker document states which member moves in Y. A manual photo, one
  review and one drawing point to a moving bed on three of them and a
  moving gantry on the Air; that is not enough to state it.
- `sainsmart-genmitsu-3030-prover-ultra`: stated (fixed gantry, moving
  bed) for a sibling model only.
- `maxicam-s0609`: no document of the model was found.
- `mikron-wf3-dcm-linuxcnc`: the table moves along and up, the ram moves
  across; no source states which of the two 500 mm travels is X.
- `sodick-alc400g`, `sodick-aq600l`: no maker document states whether X
  and Y move the table or the column.
- `tormach-xstech-pro`: the maker's parts diagram is of the xsTECH; none
  was found for the Pro.

**Considered and dropped.**

- Nest each open file by its likely class. Dropped: a guessed structure
  is a wrong model that looks checked.
- Nest only U and V of the Sodick files under the head (the upper guide
  moves in U and V on each wire EDM). Dropped: X and Y would still read
  as "table" with no source, and a half-stated file looks finished.
- Add a `table` part under the last table slide, as the issue sketches
  (`base -> Y -> X -> table`). Dropped: a new part adds a second table
  body to the generated model and a new id to each file. The `base` root
  stays the table part, as in the ten files that were nested before.
- Rename the part ids to fit the new place (`col` is the Z slide of a
  gantry router too). Dropped: an id is named in the findings of
  `camcraft-sim check` and in user copies; the issue asks for nesting.
- Change the reader so that a lathe's slides read as moving the tool.
  Dropped here: it is a rule of the reader, and the issue is about the
  files.

**What else changes.** `parse_mch`, `mirror()`, `script_props()` and the
validator give the same output for each of the 71 shipped files. What
follows the order of the tree changes for the 39 files: the axis rows of
the Machines pane and of the machine editor are listed in the new order
(Y, X, Z on a mill, where Z, Y, X was), and the row of an axis that now
carries the head is marked so (`AxisRow::carries_head`).

**Not changed here.** The style note of `assets/machines/AGENTS.md`
still says "`head` beside the axes". This PR edits no `AGENTS.md` file;
the note is left for a collaborator to change to "nest `head` under the
axes that move it", so that part of the issue stays open.

**Cost to change later.** Low. One open file is finished by nesting its
parts and moving its row from `OPEN` to `SIDES` in the test. A rule for
lathes is one change in `crates/post/src/machine/tree.rs` and the four
rows.
