## #7290 - solidcore moves to rev 57944e68, the fork synced on 2026-12-16 (3D body sweeps)

**What was decided.** The six solidcore git pins in `crates/kernel/Cargo.toml`
move from `3e0426aa` to the full rev
`57944e68a47dea39fda65a0e7fb295746a907436`. That is tangency-labs/solidcore
main; NeoTech/solidcore main was fast-forwarded to it (no force) on the
maintainer's order of 2026-12-16 ("forward the solidcore fork, update and
repin"). The earlier hold on bumping is lifted by that order. The rev in
`assets/ui/LICENSES.md` moves with it. The NOTICE and LICENSE blobs are
byte-identical at 3e0426aa and 57944e68 (same sha1 sums).

**Code changes forced by the bump (crates/kernel only).** `EvalSurface` and the
record types now carry `solidcore_record::Vec3` (the `cad_values` vector), not
`solidcore::Vec3`. `mesh_bound.rs`, `mesh_pole.rs`, `mesh_bound_spline.rs`,
`mesh_redivide.rs` and `tests/machining_mesh_bounds.rs` use the record
vector; the `solidcore_tess::vec3` conversion in `mesh_redivide.rs` tests is
dropped. No behaviour change by design.

**Supply chain.** `Cargo.lock` changes only in packages of the
NeoTech/solidcore git source. The six direct packages and their existing
dependents move to the new rev. `cad-nurbs` is gone (it became
`solidcore-nurbs`). Nine packages are new, all from the same workspace, same
Apache-2.0 licence, same LICENSE and NOTICE: `solidcore-develop`,
`solidcore-faceted`, `solidcore-hlr`, `solidcore-local`, `solidcore-meshfit`,
`solidcore-nurbs`, `solidcore-par`, `solidcore-threads` and
`solidcore-weld-values`. A new package needs the maintainer, so the PR is
labelled `needs-maintainer`.

**Dropped.** No other dependency was updated.
