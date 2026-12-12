## #5933 - Orbit frames with a large part and many toolpaths

**What was decided.** The measurement came first: a release probe
(`egui_app::tests::orbit_frame_cost`) on fig8 with a 180 000-triangle
imported plate and 15 generated paths of 1 100 moves each. The toolpaths
were not the cost: an orbit frame built no path line and uploaded
nothing, and hiding every path left the frame as slow. The cost scaled
with the size of the imported mesh. Each frame walked every triangle of
every model several times, for values that change only with the mesh or
its pose. The fix caches those answers on their inputs, and the scene's
upload gate compares the scene by identity before it walks floats:

- `body_extent::BodyExtents` caches each body's world bounds, keyed on
  the facet allocation (a `Weak`, compared by pointer), its length and
  the pose bits. The triad length (`interact::gizmo_len`, three calls a
  frame) and the floor (`floor::floor_z`, the grid and the shadow key)
  read it.
- `setup_align::models_aabb_in` (the Top/Bottom of Model heights, which
  the operation status resolves several times a frame for every
  operation in the browser, the status bar and the operation page)
  folds the bounds in place instead of copying every model's mesh twice,
  and keeps its answer for its exact inputs (`setup_align_memo.rs`:
  each body's facet `Weak`, length and pose bits, in order). A kept
  answer is bit for bit the walk's answer (pinned against the old copy
  in `setup_align_bounds_tests.rs`), so the stamp, the heights and the
  generated paths read the same value; nothing posted changes.
- `egui_app::scene_gate::SceneGate` replaces the `u64` digest gate. It
  holds the cache allocations the scene shares (path lines, model and
  stock vertices, shade data) and compares them by pointer and range;
  a different identity falls back to the old content digest, so a fresh
  allocation with the old content still uploads nothing.

**Why.** The frame-cost rule of `crates/ui/AGENTS.md`: a still frame
computes no derived geometry again, and the key is the input (an `Arc`
that a change replaces), never `doc_version`. The gate holds the
allocations it compared, so an address cannot be freed and reused with
other content while the gate still names it.

**Considered and dropped.**
- Moving the toolpaths to a new GPU path renderer (the reporter's idea):
  they already are GPU line buffers, uploaded once; the measurement put
  no cost there.
- Changing `GpuPart.verts` to an `Arc` to drop the per-frame vertex copy
  in `collect_parts`: 32 constructors across the UI tests; the copy
  measured about 1-4 ms, so it stays for a later issue.
- Caching `operation::status_of` per frame in the UI: it would hide the
  cost, not remove it, and a frame-scoped status cache needs a key for
  every input of the stamp. The bounds memo removes the walk at its
  source, for the generator and the stock fit too.
- A frame cache for `camcraft_app::model::solid_world_aabb` itself: its
  per-frame caller is the triad, now on the UI's body bounds; the app's
  other callers run on commands, not frames.

**Cost to change later.** Small: each cache sits behind the function
that reads it (`gizmo_len`, `floor::lower`, the Model page,
`models_aabb_in`, `view_pass::sync_scene`).
