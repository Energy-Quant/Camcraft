## #7475 - The undo of a model update restores each stock copy from its own snapshot

**Decided:** `UpdateModel` saves one snapshot for each `FromModel` stock copy
of the model, keyed by the stock's own name: facets, revision, chord, cause
and hole. The undo gives each copy its own snapshot back. A copy that has no
snapshot (it did not exist when the update was made) is left as it is. The
redo writes the new mesh to each copy, as before.

**Why:** the old code kept the facets, chord and hole of the first copy only
and wrote them to each copy at undo. Its comment said that each copy holds the
same facets. That is false when a model is deleted and a different model is
imported with the same name: two setups then hold copies of two different
models, and the undo gave one setup the stock of the other (the issue measured
502.5 mm3 too little material, with the operations still "current"). A wrong
stock is a silent wrong answer (Prime Directive).

**Dropped:** (1) refuse the update when the copies differ - this would block
a normal re-import of the model for no reason, because the update itself
writes the same new mesh to each copy, which is correct. (2) restrict the
update to the copies that hold the same facets as the model - a larger change
of the propagation law (M3.1 B), outside this bug.

**Cost to change later:** low. The snapshot is private to the command
(`update_model/stock_restore.rs`); no file format or MCP shape changes.
