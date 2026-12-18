## #6166 - move the last `import_failure` field out of `state.rs`

**What was decided.** The last import field of `State` (`import_failure`,
the #5955 "last failed import" record) moves into the existing import state
module as `ImportState::failure`. Code outside the `state` module reads and
writes it through two slot accessors on `State` (`import_failure()` and
`import_failure_mut()`), placed in `state_import.rs` next to the other
import logic. The field's doc comment rides with the field.

**Why.** Issue #6166 asks for the import state to live in its own module
and for `state.rs` to get smaller. PR #6653 moved three fields; this one
field remained (a review comment on that PR named it). The move finishes
the issue's Done means with the smallest diff: `state.rs` loses 4 lines,
every use site keeps its shape, and the behaviour is unchanged.

**What was considered and dropped.**

- *Keep the residue and let a collaborator close the issue* (the other
  option in the review comment): dropped. The issue's Done means names the
  move, and the move is mechanical.
- *Widen the visibility of `import` or of the `ImportState` fields*:
  dropped. It would leak the worker channel, the stop flag and the drain
  flag over the whole crate. PR #6653 keeps `import` private on `State`;
  this change keeps that pattern.
- *Accessors that return `Option<&T>` and `Option<&mut T>`*: dropped for
  the slot pair (`&Option<T>` and `&mut Option<T>`). With the slot pair
  every outside use is a pure re-path (`state.import_failure` becomes
  `state.import_failure()`), and the two test setup writes become
  `*...import_failure_mut() = Some(...)`. The diff stays mechanical to
  check.

**What it would cost to change later.** An idiomatic `Option<&T>` accessor
can replace the slot pair later without touching any other use site. The
field stays in `ImportState` either way.