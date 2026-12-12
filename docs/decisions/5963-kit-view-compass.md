## #5963 - The view compass of the SolidCraft kit replaces our view cube

**What was decided.** The corner widget of the 3D view is the kit's
`view_compass::Compass` as it is (six signed axis tips, Home chip, drag to
orbit), drawn from the camera's own axes. CamCraft's cube drawing is deleted:
`viewcube.rs` (cube faces, face / edge / corner ray cast, disc),
`viewcube_label.rs` (face lettering) and its tests. What stays is CamCraft
content in the kit's slots: the WCS and view caption under the compass
(`compass_caption.rs`, renamed from `viewcube_caption.rs`) and the hud layout
(`viewport_hud.rs`, renamed from `viewcube.rs`: pane arithmetic for the compass
footprint and the bottom bar).

Every camera action goes through the command table's own door,
`viewport_toolbar::press`:

| Compass | Runs | Also reachable by |
|---|---|---|
| Tip X / -X / Y / -Y / Z / -Z | `view.right` / `view.left` / `view.back` / `view.front` / `view.top` / `view.bottom` | Toolbar buttons (Front, Top, Right by default; Back, Left, Bottom from the catalogue), View menu, command search |
| A second click on the view already shown | the opposite standard view (the kit's tip text promises it) | same rows |
| Home chip | `inspect.frame` (Frame all) | Toolbar Frame, F key, View menu |
| Drag on the compass | orbit of `state.cam` by the pointer travel, as a viewport drag does | Orbit tool, viewport drag |

The kit's tip text comes from a one-message English catalogue that the hud
installs (`ui.view_compass_tip`, the same id and words as SolidCraft's; the
kit's `ui.view_compass_tip_snap` is not installed because `SNAP_HINT` is off). The kit's glyphs come from `solidcraft_look::glyphs`
(already a dependency); the Home chip uses the `home` master that the kit icon
set of CamCraft already holds.

**Unavoidable deviations (listed, as the owner asked).**

1. The 45 degree edge views and the three-axis corner views that a click on a
   cube edge or corner gave are no longer a click. The compass has no such
   targets. The isometric view stays one press (toolbar Iso, `view.iso`), and
   any other angle is a compass drag or the Orbit tool. Every standard view
   and Iso stay reachable.
2. The compass's Turn Around chip is not shown: it needs a camera command
   that does not exist here and the issue does not ask for it.
3. New direct dependency `solidcraft-ui-text` on `camcraft-ui` (same pin; it
   was already in the lock through the kit, so only the dependency list of
   `camcraft-ui` in `Cargo.lock` gains a line). The kit reads its hover text
   through it, so the host must install a catalogue.
4. The view cube inks of `ground_ink::cube()` (`disc`, `rim`, `face_*`,
   `label`) are no longer read by any drawing; the theme keys stay because
   the theme file tests and the move handles and bar still read the others.
   Removing the dead keys is a theme-file change for its own PR.
5. The compass is a painted, pointer-only surface like the cube was; keyboard
   and AccessKit parity is the command table (the rows above carry labels,
   roles and shortcuts), not the compass itself.

6. **A second click on the view already shown reverses it.** The old cube
   never did; the kit's tip text promises it ("Click again to reverse"), so
   `apply` turns to the opposite standard view. New behaviour, not a copy.
7. **No Shift-snap hint.** The kit's tip can add "hold Shift to snap"; a drag
   here has no snap (the viewport's own orbit has none), so `SNAP_HINT` is
   off and the catalogue holds only the plain tip text.
8. **The pick footprint is the 108 px square**, as the cube's box was, so the
   corners of the square outside the 49.5 pt circle still swallow a press
   (never arming a viewport gesture); only the circle starts an orbit.
9. The cleanup of the unread cube inks is #6036.

**Why.** Owner decision of 6 Dec 2026 (#5963): CamCraft conforms to SolidCraft
in all cases; no local look-alike copy stays. The compass keeps the TOP /
BOTTOM roll behaviour that #622 fixed because a tip goes through
`Camera::toward` like the cube did, so every standard view stays reachable.

**Considered and dropped.** Keeping a cube beside the compass (a look-alike
copy, refused by the owner decision). A `Home` that restores the isometric
only: `inspect.frame` already lands on it and also reframes the document.
**Cost to change later.** Adding a corner / edge target is a kit proposal to
SolidCraft, not a local patch.
