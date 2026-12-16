## #6868 - Show machine: the generated model of a 3-axis mill in the viewport

**Decided.**

1. **The box.** A checkbox **Show machine** in the Browser's View controls,
   under the two envelope boxes. It is view state (`State::show_machine`):
   off by default, no command, no undo entry, not saved. The picture is the
   generated model of #2584 (`camcraft_sim::machine_model`), drawn as
   outlines in one new line ink (`LineInks::machine`, a steel grey; like
   each line ink, no theme-file key sets it).
2. **The placement rule.** The program does not know the work offset in
   machine coordinates (#3127), so the picture stands by a stated rule:
   - the table top (the top of the highest body of the work side) is at
     the viewport floor (`crate::floor`, #2172), as the envelope box is;
   - with no playback the spindle nose is over the setup work origin in X
     and Y (the origin `posting::wcs_context` gives, as the envelope
     reads it), at the length of the Z travel above the table top: the
     top of the envelope box;
   - while the transport is up the nose is on the tool axis of the
     playback marker (`sim_marker_pose`), at the top of the tool that the
     playback draws there (`JudgedOutline::top`: the tip plus the cutter,
     the shank and the holder). A frame with no drawn tool puts the nose
     on the program point.
3. **The pose.** The tool point from the table top (nose minus work
   origin in X and Y, nose minus floor in Z) is the value of the three
   linear parts in `MachineModel::pose`. The shared map states the
   direction of each part: a part that moves the tool goes with its
   value, a part that moves the table goes against it. So the spindle
   stands from the part that carries the work by exactly the axis values.
   What is true: the relative place of each two bodies for these axis
   values. What is not true: an absolute place. The viewport is fixed to
   the part, so the whole posed picture is shifted to keep the nose on
   the marker and the table top on the floor. The part that carries the
   work then stands still, and the bed, the other slides and the head
   move about it. In the shop the table moves under the spindle; in the
   viewport the machine moves about the part. The picture is upright in
   world X, Y and Z, as the envelope box is: it does not turn with a
   turned work coordinate system, and it does not mirror on a flipped
   one.
4. **Program values, not posted words.** The pose takes program values.
   The sign of an inverted axis (#373) belongs to the posted word, which
   `camcraft-sim check` reads back; the picture does not read it, so an
   inverted axis moves in the picture as a standard one does.
5. **What a 3-axis mill is.** The machine kind is a mill; the part tree
   has no rotary part; exactly one linear part drives each of X, Y and Z
   (by the letter rule of the shared map) and none states an axis that is
   not along +its letter; and the generator makes a block for a table,
   a block for each of the three slides and the spindle cylinder.
6. **The disabled box names its reason.** Three reasons, each a tooltip:
   no machine mounted ("Mount a machine on the active setup to show the
   machine."); not a 3-axis mill ("only 3-axis mills in this version",
   with what the machine is); the model cannot be built ("The machine
   model cannot be built: ...", with the refusal of the tree reader, of
   the map or of the generator, or the notes of `MachineModel::notes`
   when a steel body has no stated size). Of the shipped library two
   machines state each size today (VMC 3-axis, Doosan DNM 5700). The
   others (for example Haas VF-2: no spindle body size) are disabled
   with the note of the generator. No size is guessed.
7. **The tool envelope is not drawn.** It is the room of the largest
   tool, not steel. During playback the real tool is drawn at that place.
8. **Outlines only, in this slice.** Each block is its 12 edges; the
   cylinder is its two rings and four lines along it. The issue also
   asks for faint faces; they are not in this slice. The blended faces
   of the viewport are the stock pass (`fs_stock`: the verdict classes,
   and class 4 for the incoming stock of #406) and the region fill, each
   with a fixed ink. A machine face is a new class there and an overlay
   stock part. It then joins the draw order of the stock, its wire and
   each display mode (shaded, wireframe, hidden edges), and the scene
   uploads again at each playback frame. That is a slice of its own.
9. **Where the map lives.** The rule that maps a `.mch` part tree to the
   generator's input moved from `camcraft-simview` (`check/model.rs`) to
   `camcraft_sim::machine_model::spec_of_tree`. It reads plain rows
   (`TreeRow`), so `camcraft-sim` still has no edge to `camcraft-post`
   (#2574). Each reader of a part tree (`camcraft-simview`, and
   `camcraft_app::machine::model_view` for the viewport) copies the
   facts of a `TreePart` into a row, field for field, and decides
   nothing. No crate gets a new dependency: `camcraft-app` and
   `camcraft-simview` already depend on `camcraft-post` and
   `camcraft-sim`. The output of `camcraft-sim check` is unchanged.
10. **The part tree comes from the mount path.** The document stores the
    parsed `Machine`, not the tree. The picture reads the tree again from
    the file that the mount path names (a shipped entry by its library
    name, else the file, the session's copy first). A file that is gone
    is a named reason.
11. **Two kept values (the frame-cost rule, #2238).** In
    `ui::machine_view::ModelCache`, on the frame cache: the model, keyed
    on the mount (path and machine value, compared for equality); the
    lines, keyed on the model and the bits of the nose, the work origin
    and the floor. A still frame builds neither again. With the box off
    nothing is read.

**Why.** A user who sets up a part wants to see the table, the slides and
where the spindle comes from. The envelope box shows only the travel
volume. The generated model exists already; a stated placement rule makes
it a guide without a number that the program does not have.

**Considered and dropped.**

- *The bed fixed in the viewport, the table moving under the part.* The
  part and the playback marker are fixed to the viewport's frame. A table
  that slides away under a part that stands still shows a contact that is
  not there.
- *The nose on the program point during playback.* The spindle cylinder
  would cover the drawn tool and reach into the part.
- *A dependency of `camcraft-sim` on `camcraft-post`* (so that the map
  reads `TreePart` itself). #2574 decided against that edge, and it would
  import fewer than five items. The cost of the rows is one copy function
  of about 25 lines at each of the two readers.
- *The map in `camcraft-app`.* `camcraft-simview` must not depend on the
  document engine (#2574).
- *Drawing what there is for a machine with no spindle size* (table and
  slides only). The issue asks for a disabled box with the reason. A
  picture with no spindle has no nose to place.
- *Faces through the stock or the region-fill pipeline as they are.*
  They would paint the machine in the stock's or the region's ink.
- *The envelope ink for the machine.* With both boxes on the two could
  not be told apart.

**Cost to change later.** Low. The box, the rule and the caches are in one
UI module (`crates/ui/src/machine_view.rs`) and one app module
(`crates/app/src/machine/model_view.rs`); nothing is saved in a project and
no check reads them. A rotary machine, a lathe or a real work offset
(#3127) changes `place` and the gate of point 5 only. Faces add a draw
class and leave the rule as it is. The row type of the shared map is used
by two readers; a new fact of the part tree is one new field there.
