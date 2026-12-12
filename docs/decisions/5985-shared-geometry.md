## #5985 - Shared geometry, slice 1: the geometry entity and its file rows

**What was decided.** The UI owner accepted the design note on 7 Dec 2026, with
every recommended option. A shared geometry is a named pick list of the
document. Operations will link to it in later slices. This PR is slice 1 of
seven, and adds only the entity, its commands and its file rows:

- A geometry is an entity with the component `GeometryDef { label, order,
  items }` (`crates/app/src/schema.rs`). Its entity name is a stable key
  `GeometryN`, the first free one from 1 (`shared_geometry::next_geometry_key`).
  The person sees the label. A label is trimmed and must be 1-120 printable
  characters. It must not be the key of another row or the label of another
  geometry. A geometry has no type and no setup: it belongs to the document.
- A geometry is not a model (`model::is_model`). Its label is not a free name
  for a new entity (`model::name_is_free`), as with model group labels.
- `CreateGeometry`, `RenameGeometry` and `DeleteGeometry` are undoable
  commands (`crates/app/src/commands/shared_geometry.rs`). Create refuses an
  empty pick list. It refuses each pick that `SetOperationGeometry` refuses
  (the same `valid_pick` check, which is now `pub(crate)`). It drops an exact
  repeat and keeps the order. Rename changes the label only. Delete removes
  the entity and touches no model. A generic `DeleteEntity` of a geometry
  keeps its definition, and its undo restores it.
- File: a geometry is a row of kind `geometry` with a `geometry` record
  (`label`, `order`, `items`, the existing pick format). Each save of a
  document that holds a geometry writes version 96, a conditional step in the
  style of v91 (`SHARED_GEOMETRY_PROJECT_VERSION`,
  `crates/app/src/project/shared_geometry_dto.rs`). A file without a
  geometry writes and reads exactly as before, and keeps its version.
- Load and save refuse a geometry row by name in these cases: the key is not
  canonical, the record is missing or rides on a different kind, a different
  payload or a non-identity transform is on the row, the label is bad, the
  pick list is empty, a pick names no entity, a pick is repeated, two
  geometries share a label or a display order, or a label is the key of
  another row. A load does not check that the picks resolve. The picks of an
  operation are not checked at load either: a pick that is lost is reported
  when the operation is generated.

**Why.** The design note (option A) chose a named entity with a stable key,
as with model groups. A rename then changes no reference, the file stores
only the reference, and the version step makes an older reader refuse the
file instead of dropping the rows. Slice 1 adds no link. No operation reads a
geometry yet, so no stamp, generator or post output changes.

**What was dropped.**
- The name `GeometryDto` for the file record: `project::GeometryDto` is
  already a tool component record (`component_wire.rs`). The record is
  `SharedGeometryDto`. The module is `shared_geometry`, because
  `crate::geometry` already names the geometry crate.
- The version number is 96, the first free step above v95 (#4670) on `main` today.
  If a different step merges first, the number moves at the merge refresh.
- `DeleteGeometry` has no "refuse or detach all" mode yet. No operation can
  link to a geometry before slice 2, so a geometry has no users. Slice 4 adds
  the mode.

**Cost of a later change.** The key format, the row kind and the record
fields are a file format. A change after a release needs a new version step.
The MCP tools for these commands are slice 5 of #5985, which stays open.
