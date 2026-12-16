## #7367 - two tests that pinned words which main had changed

**Decided.**
- `the_stacked_shared_wall_solids_generate_3d_finish_and_pocket_with_no_gouge`
  reads the status of each operation with `status_word::assert_word`, as its
  heavy sibling does since #6165 (#6123). The word must be the exact word
  that the `verify` reply gives: `ok`, `needs_review` or `unsafe`. Each
  no-gouge assertion stays as it was.
- `merge_ready_refuses_author_only_evidence_without_independent_agent_provenance`
  pins "wrote no commit of the PR" and "is independent of the PR". These are
  the words that #7356 gave to the rule. The old pin was "did not write".

**Why.** #6928 was reviewed before #6165 merged, and it merged after it. #7349
removed the pinned words of the skill. In the two cases the product and the
rule are as intended, and the test had the old words.

**Dropped.**
- A revert of #6928: it would bring back the test of more than 60 s.
- `unsafe` as a fixed word in the twin: the law of `status_word.rs` is that the
  word follows `verify`.
- A change of the skill text: its present words state the same condition.
