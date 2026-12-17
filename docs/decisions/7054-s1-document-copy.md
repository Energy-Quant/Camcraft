## #7054 - S1: the document copy seam and its component census

Slice S1 of part 2 (the post job). It adds the copy only. No UI caller
and no change to the posting code.

**What was decided**

- The copy goes through the project file as data, not as JSON text:
  `Staged::of` calls `project::collect` on the caller's thread, and
  `Staged::into_world` applies that file to a `world::new_world()` on
  the thread that will post (`crates/app/src/document_copy.rs`).
- `check_and_apply` is `pub(super)` in `project`. A new
  `project::apply_noted(world, file)` (`project/wire.rs`) is the open
  of a file that is already read; `open_noted` now parses the text and
  calls it. The copy calls `apply_noted`, not `check_and_apply`.
- `check_and_apply` reads no file on disk. The scout found no
  `std::fs` call in `apply.rs` or in what it calls (`assembly_wire`,
  `sketch_dto`, `machine::set`, `posting::post_set`,
  `post_source::document_set`, `setup_post_options::script_document_set`
  only write the world). The built-in post and machine texts
  (`posting_files.rs` `read`) are read later, by the post, at the same
  time as in a post in the window.
- The fixed point compares text: `ProjectFile` has no `PartialEq` and
  no `Clone`. `into_world` serializes the staged file before it applies
  it, collects the copy, and serializes again. The two texts must be
  equal. Both serializations run on the copy's thread.
- A copy with load notes is a failed copy (`NotCopyable`).
- The census (`document_copy/census.rs`) has one row for each of the
  52 component types of `crates/app/src`: the 51 of `register_schema`
  and `ModeledThreads` (registered lazily, `modeled_threads.rs`).
  Classes: 46 collected, 4 re-derived (`GeoSig`, `FeatureNamesMemo`,
  `GeomPrintMemo`, `FirstTraverseCache`), 2 session-only (`Selected`,
  `ToolPickerRevisions`; the post reads none). The theme and the colour
  vision are not components since #6893 (they live in
  `app::prefs::SessionPrefs`), so they have no row; the post gets only
  the world, and the open leaves the theme alone (`project/apply.rs:777`).
  Two collected rows have a session-only field: `StockSourceOnly`
  (`incoming_stock_print`, read by the post, carried by `Staged`) and
  `ModelSource` (`base`, not read by the post).
- [V1] The census is checked against the source: a unit test scans
  every `#[derive(Component)]` in `crates/app/src` and fails on a type
  without a row or a row without a type. At run time, `census::guard`
  walks the component entities of the live world. A component in use
  (`world.count > 0`) that is not a flecs component and has no row
  gives `NotCopyable("unclassified component <path>")`. A component
  without a name cannot be matched to a row, so it is unclassified too
  (the guard fails closed). Tags are component entities with a size of
  0 in flecs, so the guard sees them (pinned with an unclassified tag).
- [V2] A compare reads an entity component by entity name and a
  singleton on the world. A missing singleton reads as its default (the
  default-omission law of `collect`). `PostRef` and `PostSource` are
  compared both ways (document singleton and setup entity).
- The compares use the `Debug` text of the value. Eleven of the types
  have no `PartialEq`. `Debug` text of a derived `Debug` is at least as
  strict as `PartialEq` (it tells `-0.0` from `0.0`). `ModelSource`
  compares `path` and `sha256` only (`base` is session-only). `Wcs` is a
  tag: its compare is presence.
- The session file store is per thread (`session_files.rs` STORE). Any
  open session post or machine gives `NotCopyable` with the names.
- The carry engine is per thread: `Staged` records the caller's engine
  and `DocumentCopy::run` installs it around the post.
- `new_world` empties the carried-body cache of its own thread. So
  `into_world` must run on the posting thread, never on the document's
  thread (S3: the landing fallback included). The pin shows both sides,
  and the doc comment of `into_world` says it. No run-time check of the
  thread: Rust has no portable test for the main thread, and a test
  harness can run a test on its main thread.
- The fixed point is the production guard against an asymmetry of
  `collect` and the open. Its pin sets a compensation span that does not
  chain onto its moves on a live toolpath: `collect` saves it, the open
  drops it (`PathDto::to_cache` keeps sane spans only), and the copy is
  refused with "the copy does not save as the document".

**Plan claims checked on origin/main 3abb5717d**

- All cited lines of plan 1.2 to 1.4 hold, with these corrections:
  `register_schema` lists 53 calls at `schema.rs:1157-1209`; the 54th
  type is `ModeledThreads`. The session store fns are `post_names` and
  `machine_names` (`session_files.rs:146-152`). The carry engine is
  `stock_sim::carry_engine` / `with_carry_engine`.
- Not every collected field is restored for every kind:
  `Revision` and `ReducedFidelity` are written for all kinds but
  restored only on models and stocks (`apply.rs:818`, `:825`, `:858`,
  `:862`). The component compare of the session pins is the check.

**How the pins post**

- The catalog pin posts each of the 21 catalog cases and the four
  `first-*` examples with `post_mounts` on both sides. The session
  pins (the casting with and without the acknowledgement, the edited
  casting, the two-setup carried block, the regenerated `first-part`)
  post with `post_mounts` and `post_per_op` on both sides. Each posts
  into its own temporary folder.
- Two catalog cases run in the heavy lane: `multiaxis/wrap-right-inch`
  (69.8 s for open, copy and two posts on a loaded build host) and
  `multiaxis/wrapped` (46.5 s), from the `copy-post ... elapsed=` lines
  of the pin run.

**Dropped**

- The Agie wire session case of plan 1.4 step 2. Its builder is private
  to `tests/agie_native.rs` (about 110 lines to copy). The Agie
  one-mount post stays in the window until S6, so S6 adds that case
  with its own pin.
- A copy through JSON text (`save_text` and `open`): it costs a parse
  and gives nothing that the data path does not.
- A guard that walks every entity and each of its components: the walk
  over the component entities with `world.count` sees the same set of
  components in use, and its length does not grow with the document.

**Cost to change later**: low. The module has no caller yet. A new
component type fails the source-scan test until it gets a row.
