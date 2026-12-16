## #6387 - "check to rerun" is proven by a recomputed stamp, not by a second stored stamp

**Decided.** A new edit state `RerunCheck` reads when an operation is stale
and ONLY its program-ahead term moved. The proof is a recomputation: this
thread remembers, for each stamp it computed, the program-ahead term that
went into it (`operation/rest_term.rs`). The edit state computes the stamp
again with the OLD term in place of the live one. If that equals the stored
stamp, no other input moved. The stamp, the post gate and the project file
are not changed.

**Why.** A second stored stamp needs a new field on `Operation`, a project
format step and a new post clause: three safety-floor changes. The
recomputation reads the same stamp that the post reads. A missing or wrong
memory cannot give a false word: the check is an equality, so every doubt
reads `Regenerate`, the stricter word. `RerunCheck` blocks the post exactly
as `Regenerate` does, and the row action is the same regenerate.

**Carried setups.** The program-ahead term of an operation in a setup that
is entered with a carried body also holds the origin setup's stock, the
turns and the carry refusal (`rest/across.rs`). That term is never noted:
such an operation reads `Regenerate`, also when only Setup1 changed a path.
This is the stricter reading: the card must not say "only the earlier
operations changed" when the stock moved too (pre-review of #7239).

**Words.** "Check to rerun" says only what is proven: the earlier
operations changed, and the stock check is out of date. It does not say
that the path is valid, because a rest-machining operation reads the
program ahead for its path too.

**Dropped.**
- A stored verification stamp (new field, format step, new post clause).
- A "path still valid" claim. No fact proves it for every operation kind.
- A process-wide memory: the world is not shared across threads, and a
  thread-local needs no lock.

**Cost to change.** A project that is reopened on a new thread reads
`Regenerate`. A stamp that reads current notes its term at the first read;
an operation that was already stale when the project was saved never gets
the word in the new process until it is regenerated. The memory restarts after 4096
stamps and then reads `Regenerate` for older ones.
