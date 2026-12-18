## #7549 - Mouse mappings shared with SolidCraft

**Decided.** CamCraft gets a "Mouse mapping" setting (Settings >
Navigation) with SolidCraft's list of mouse mappings, the same ids and the
same bindings. The chosen id is a per-user preference: the key
`mouseMapping` in `prefs.json`, written only after a person chooses one. The
3D view's middle and right presses, the left drag and the two-button middle
drags (NX, CATIA, FreeCAD) follow the mapping.

**The default stays CamCraft's own mapping** (middle orbits, right pans) as
the row `camcraft`, until the maintainer answers the ASK on the issue
(option a of the issue). To make SolidCraft's default (`fusion`) the
default for each person who never chose, change `DEFAULT_PRESET` in
`crates/ui/src/egui_app/nav_presets.rs` (one line) and the one assert in
`tests/nav_presets.rs` that pins it. A person who chose a mapping keeps it.

**Where the table comes from.** SolidCraft keeps `NAV_PRESETS` in its app
crate (`crates/ui-egui/src/prefs.rs`), not in the UI kit crates that
CamCraft pins (decision 655). No pinned crate holds it, so CamCraft cannot
use it as a dependency. The table and the binding lookup are ported, with a
provenance line that names the file and the pinned commit
`feb7a6ceaafe7c436fd439ac3932cfeb60b3b636` (MIT OR Apache-2.0). The table
did not change between that commit and a SolidCraft checkout of
2026-12-17. A move of the table into the kit upstream would let both apps
use one copy; that is a SolidCraft change.

**The hint line follows the mapping.** The line under the Display pill was a
fixed text ("middle orbit, right pan"), which is false in most mappings. It
now names what the middle and right buttons do in the mapping in force with
no key held, and leaves out a button that the mapping does not bind. The
text of the default mapping did not change. Dropped: the key combinations
and the two-button drags in the hint line (too long for the line; the help
text in Settings > Navigation has them).

**What is kept as it was.**
- A left drag that no binding of the mapping takes orbits, in each mapping,
  as before. A Ctrl/Shift left drag in Edge/Face mode still draws the pick
  box (#979). SolidCraft's OpenSCAD row binds the plain left drag to orbit;
  CamCraft's left drag already orbits, so that one binding is left out and
  the pick box stays.
- A latched viewport-bar tool owns every button, whatever the mapping.
- Direct touch and the touchpad keep their own law (#5941). SolidCraft's
  `touchpad` row (button-free Shift/Alt motion) is not in CamCraft's list,
  because CamCraft has its own touchpad navigation.
- The wheel: no mapping changes the wheel direction.

**Dropped (SolidCraft parts not ported).** These are SolidCraft settings
that a mapping also sets, and CamCraft has no such setting yet:
- the wheel direction that SolidWorks' row reverses (`reverse_zoom`);
- the middle double-click "fit" of SolidWorks, CATIA and NX;
- CATIA's middle click that centres the view on the point;
- "Right drag orbits" off, and mouse gestures on the right button;
- the user's own per-button map (`nav_button_map`) and the side buttons.
Each can come later as its own issue. Creo's reversed drag zoom is ported.

**An unknown id** in the file (a newer build wrote it) reads as the
default, and the start status line names it. The next save of the
preferences removes the key.

**Cost to change later.** The table is data in one file. The input
helpers are in `nav_input.rs`; the shell calls them in four places.
