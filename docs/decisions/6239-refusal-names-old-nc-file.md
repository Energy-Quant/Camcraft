## #6239 - A refused post says what is true about the file at the target

**Decided.** The MCP `post` error and the script `cam.post` error get one short
clause. With a regular file at the target: "nothing was written; a file already
at <path> is unchanged". Without one (missing path, a folder): "nothing was
written to <path>". A post of one file per operation says only "nothing was
written to <dir>". The status line says only the state, with no path:
"(nothing was written)". The clause is left out when a rollback failed, because
the error then names the files that were not restored.

**Why.** `posting_write::write_all` publishes all files or none and puts every
previous file back on a failure, and every gate refusal comes before a write, so
"nothing was written" and "a file there is unchanged" are true. The text does
not say where the file came from: it can be a hand-made file, and a post can
refuse on a folder (the native Agie job folder). The path and the sentence on
an old file are in the MCP and script errors and in the refusal window; the
status line keeps only the state, as the owner rule for status text (#6176)
asks. The pre-review of the first head asked for these changes.

**Dropped.** "From an earlier post" (not known). A claim that earlier files of a
per-operation post stand (not known; #6253 lists them). A path on the status
line. A check of the file time.

**Orphan files of a per-operation post.** A later post with fewer operations
leaves the extra files of the earlier post. No code lists or removes them. A
listing after a successful post is #6253.

**Wasm.** `Path::is_file` is a file-system call. It compiles on wasm32 (it
returns false). The browser-session post is not changed.

**Cost to change.** One module, `post_refusal_note`.
