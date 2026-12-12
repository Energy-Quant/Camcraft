## #5792 - A STEP solid that was read but not meshed is not called a corrupt STEP

**What was decided.** A refusal of the machining mesh (`MeshRefusal`) on a
STEP import is its own error: `StepError::NotMeshed` in `camcraft-geometry`
and `ImportError::StepNotMeshed` in `camcraft-app`, with the text `STEP model
not meshed: <body> could not be tessellated: <the mesher's reason> - <what to
change>`. It no longer goes out as `corrupt STEP: ...`. The wording is in
one place, `camcraft_geometry::step::refusal::not_meshed`. Where a bound of
the mesher stopped a face or an edge short of the tolerance (`FaceCapped`,
`EdgeCapped`), the text says that this is a limit of the mesher and not a
fault in the file, and says what to change: export that surface (or curve)
again in a simpler form, or import an STL. The refusal itself stays: no mesh
that is off its tolerance is handed out.

**Why.** The issue's file is valid (its author checked it with a second
kernel), and the old text sent the user to look for a fault in the file.
The reader's own refusals (syntax, an entity it cannot read, a unit) keep
`corrupt STEP`, because there the file is what failed.

**The cap itself is not lifted here, and was not reproduced here.** The
issue's reading is `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` on
a face of degree 8 x 7. Measured on `main` at `8c522259e`, release build,
with `box.step` and its top face replaced by a spline that takes the
heights of a wave of the issue's proportions (two waves by one, 6 % of the
side high, tolerance 5e-5 of the side):

| Face | Result |
|---|---|
| degree 8 x 7, 12 x 12 control points | meshed, 108,066 triangles, 2.82e-5 measured |
| degree 8 x 7, 21 x 21 control points | meshed, 107,552 triangles, 2.82e-5 measured |
| degree 8 x 7, 9 x 8 control points (one patch) | meshed, 153,892 triangles, 2.84e-5 measured |
| degree 3 x 3, 21 x 21 control points | meshed, 106,638 triangles, 2.86e-5 measured |

So the degree alone is not what the planner's bounds stop at. The test
`a_degree_8_by_7_wave_face_meshes_within_tolerance` (kernel, heavy lane)
keeps that reading. What differs in the issue's file is not known: its face
is trimmed 0.001 mm inside the surface, its boundary is not flat, and its
edges are the intersection curves of a boolean operation. The file is made
by the OpenCASCADE script of the issue; this session could not run that
script, so the file was not available.

**Considered and dropped.**
- *A finer mesh through `solidcore_tess::mesh` with a size function*
  (`size_at`, the one public parameter that makes a face finer; the
  planner's `MAX_FACE_GRID`, `MAX_LINES` and `MAX_REFINE` are private
  constants of solidcore-tess). Dropped for now: without the failing file
  there is no reading that shows it helps, and a retry that is not measured
  only makes each refused import slower.
- *A new variant for each `MeshRefusal`.* Dropped: one variant with the
  mesher's text is enough to say whose limit it was.
- *The same change for the hole refusal* (`open_refusal`, "would import with
  walls missing") and for the tool-body import (`camcraft-tools`
  `mesh_body`). Not changed: they are not on the path of the issue.

**Follow-up.** With `wave8.step` from the issue's script: find which bound
of solidcore-tess stops the face (the `caps` of its `OverTolerance` entry
say `GridThinned` or `Refine`), then lift it in `NeoTech/solidcore` and
update the pinned commit, or try the `size_at` retry here with the file as
the pin.

**Cost to change later.** Low. The two variants carry one string; a caller
that matches `ImportError::Step` for a mesher refusal must also match
`ImportError::StepNotMeshed` (no such caller exists today).
