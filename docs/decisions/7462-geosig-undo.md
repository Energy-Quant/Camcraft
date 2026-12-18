## #7462 - an edit after an undo never reads the digest of the undone edit

**What was decided.** `model::set_facets` drops the `GeoSig` memo at each
landing of facets. The memo is no longer kept valid by the revision counter
alone. The fix and its pin
(`an_edit_after_an_undo_never_reads_the_digest_of_the_undone_edit`) are the
model part of qsmits' commit 384668509f (branch `issue/6374-s5-replace-d`),
ported with credit as its own PR on the maintainer's order.

**Why.** Undo pins the counter back. The next edit then counts up to a number
that different bytes had before, so a memo keyed only by the counter gave the
digest of the undone edit, and an old path counted as current.

**Considered and dropped.** A PR from the whole qsmits branch: it also carries
the unmerged #6374 thread work, which is out of scope here. A counter that
never goes back (a separate epoch): larger change to undo and the loader; not
needed when the memo drops at each landing.

**Cost to change later.** Low. One line in `set_facets`; an undo/redo cycle
re-hashes once instead of hitting the memo.
