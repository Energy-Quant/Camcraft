## #7047 - Bore skip note for a hole narrower than the tool

**Decided.**

1. Detect holes and a picked hole give a Bore op (Rings strategy) a
   separate skip note when the cutter does not fit inside the hole. The
   fit test is the mouth door of the Bore generator:
   `R - (tool_diameter / 2 + stock_to_leave) <= 0`
   (`crates/motion/src/machining2d/bore.rs`). The note names the hole
   diameter, the place, the tool diameter and the stock to leave, and
   asks for a tool smaller than `hole diameter - 2 x stock to leave`. When
   that value is zero or less, it asks for a lower stock to leave.
2. The set of skipped holes does not change. These holes were skipped
   before, under the ring-budget note.
3. The ring-budget note ("within 4096 rings, or its floor reach is too
   small") keeps its text for the holes where the cutter fits.

**Why.** The old note gave a maximum diameter from the ring budget
(26222.400 mm for an 8 mm tool), which has no relation to a 6 mm hole,
and it told the operator to use a larger tool.

**Dropped.**

- The helical strategy is not changed. Detect holes keeps a hole that is
  narrower than the tool there (`helix_leaves_core` is false for it), and
  the generator mouth door refuses it with the sizes and the place. A
  change to that keep rule changes which holes are kept, which this issue
  does not ask for.
- A structured skip reason (an enum in place of the sentence). The skip
  list is plain text in MCP and in the UI; a type change is larger than
  this bug.

**Cost to change.** Low: one function in
`crates/app/src/operation/bore_reach.rs` and its tests.
