## #4895 - A kernel stage is specified in one table with eight fixed rows

**Decided.** Each new stage of K0 revision 3 has one table with these
rows: name, `Stage` value, position in the chain, inputs, outputs,
invariants, refusals (by name), law test. The types are given in words.
The stage PR sets the Rust names.

**Why.**

- The K0 record gives each stage a type sketch, its invariants and its
  refusals. The table keeps that content and adds the position and the
  law test, so that a reviewer can check each stage PR against one place.
- A law test for each stage makes "one issue changes one shared stage"
  (**Path kernel on main**) testable: the stage PR turns its own law test
  green.
- Words in place of Rust signatures keep the design out of the code. The
  K0 signatures drifted from the crate (for example `Links` became
  `LinkPolicy`, `crates/pathkernel/src/link.rs:27`).
- Each refusal is a named `const`, as K0 asks. The names in the design are
  proposals; the stage PR fixes them.

**Dropped.**

- Rust signatures in the design, as in revision 2: they go stale at the
  first code PR.
- Prose without fixed rows: a reviewer cannot see a missing invariant or a
  missing refusal.

**Cost to change later.** Low. It is the form of a document.
