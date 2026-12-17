## #4127 - STEP assembly paths: read from solidcore's product structure, names only

**What was decided.**

- The assembly path of each body is read from the product structure that
  solidcore's public reader already gives
  (`solidcore_record::step::product::read`, the one that the placement check
  of #6707 uses). No second Part 21 scan and no second STEP parser was
  written, and the pinned solidcore commit is not moved. `read_step` reads
  the structure one time and gives it to both the placement check and the
  paths.
- A path is the list of products from the root of the file down to the
  product whose shape lists the body. Each level has the `name` of its
  `PRODUCT`, the `name` of the occurrence that places it, and the entity id
  of that occurrence. The root level has no occurrence. A product used `n`
  times gives its bodies `n` paths.
- Names are handed out as the file writes them. An occurrence with no name
  has the empty instance name and its entity id; nothing is put in its
  place.
- The paths are beside the solids, not in them: `StepRead::assembly`,
  `StepImport::assembly` and `StepModel::assembly` (kernel), looked up by
  the body's `item`; `StepMesh::solid_paths` (geometry), one entry for each
  solid. `StepSolid`, its checks and every refusal are unchanged.
- A path moves nothing. The importer still refuses a body that the
  assembly moves, turns or places more than one time (#6707). For such a
  file the paths come from a read that builds no geometry:
  `camcraft_kernel::step_assembly::read_step_assembly` and
  `camcraft_geometry::step::assembly::paths`.
- A form of assembly that is not read gives a named `NoAssemblyPath`, never
  a path: a body that no product's shape lists (`NoProduct`); a body that a
  `MAPPED_ITEM` of another product's shape places (`MappedAssembly`); a file
  with an occurrence that the structure reader does not take, or a
  structure that it cannot read (`Unread`, for every body of the file).

**Why.** The structure reader is in the dependency, is bounded against
hostile input (depth, cycles, instance count) and is already trusted by the
placement check. A second reader of the same entities could disagree with
it: the paths and the placement refusal would then speak of two different
trees. One wrong parent in a path would map a machine part to the wrong
`.mch` part, so each form that is not proved gives no path.

**Read into paths, and not.**

| Form | Result |
|---|---|
| `NEXT_ASSEMBLY_USAGE_OCCURRENCE`, plain `ASSEMBLY_COMPONENT_USAGE` | one level for each occurrence |
| Body in a representation that a `SHAPE_REPRESENTATION_RELATIONSHIP` without a transformation joins to the product's shape | the product's body |
| `MAPPED_ITEM` of a representation that is no product's own shape | the body belongs to the product that lists the mapped item |
| `SPECIFIED_HIGHER_USAGE_OCCURRENCE` | no level and no path of its own: the occurrences below it already make the instance |
| `MAPPED_ITEM` of another product's shape (an assembly written with mapped items) | `MappedAssembly` |
| `PROMISSORY_USAGE_OCCURRENCE`, `QUANTIFIED_ASSEMBLY_COMPONENT_USAGE`, an occurrence inside a complex instance | `Unread` for the whole file |
| A component kept in another file (external reference) | its bodies are not in this file, so nothing has a path from it |

**Considered and dropped.**

- A small Part 21 scan of the assembly entities in `camcraft-kernel`. Not
  needed: the entity graph is reachable through the public API.
- A path field in `StepSolid`. The issue keeps `StepSolid` as it is, and a
  refused body has no `StepSolid` but still has paths.
- The occurrence `id` or `reference_designator`, or the product `id`, in
  place of an empty name. A caller that maps names to machine parts must
  see that the file gave no name; the entity id tells instances apart.
- The placement of each instance (a matrix in millimetres) in the path.
  The importer does not apply placements yet (#6707), so a matrix here
  would be a second, unchecked statement of where a body stands. It
  belongs with the work that imports placed bodies.
- Paths for a mapped-item assembly. The mapped item has no occurrence
  entity, so the instance has no name; a path made from it would be a
  guess.
- Kernel types in `StepMesh`. `camcraft-geometry` builds for the browser
  without the kernel, so the geometry crate has its own plain path types
  and the kernel's reason as text.

**Cost to change later.** Low. The path types are plain data. Adding the
instance placement is one more field on `AssemblyLevel` when placed bodies
are imported. Reading one of the refused forms changes
`StepAssembly::from_structure` only; its test then turns from the named
refusal to a path.
