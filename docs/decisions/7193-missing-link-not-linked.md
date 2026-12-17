## #7193 - A missing linked source file is not linked to the opened file

**Decided:** `model_source::linked_models_at` skips a model whose linked
file does not exist (`NotFound` when the link is resolved). A file that is
gone cannot be the same file as the opened one, which exists. So
`import_model` with a new, existing path and the name of a model whose old
file is gone takes the by-name update (`UpdateModel`): the model is relinked
to the new file, and `changes` compares against the mesh stored in the
project, not the old file. The same skip lets the UI link watcher and the
linked import go on when an unrelated model's file is gone.

**Why:** the issue's "Done means". The refusal named the old file, which the
update never reads. The opened path is still resolved strictly: a missing
new file is still refused.

**Dropped:** (1) skipping every resolve error of a stored link: a
permission or I/O error does not prove that the files differ, so it still
refuses. (2) A special case only in `script::model_import::land` for an
explicit name: it would leave the UI paths with the same refusal.

**Cost to change later:** one match arm in `model_source.rs`; the pinning
test is `an_update_by_name_relinks_when_the_old_source_file_is_gone`
(`crates/app/tests/mcp/reimport_changes.rs`).
