## #7206 - A cut recipe keeps the operation's spindle speed override

**Decided.** `CutRecipe` has a new field `spindle_rpm: Option<f64>`.
`capture` copies the op's override, the library entry writes a
`spindle_rpm` key only when the recipe has one, and `ApplyCutRecipe`
creates the op with that override (`CreateOperation::with_spindle_rpm`).
A library that has at least one recipe with an override is written as
envelope version 3. Libraries without one stay version 1 or 2 and are
byte-stable. The reader accepts versions 1, 2 and 3. A stored value that
is not a finite number over 0 refuses the whole library, by recipe name,
like each other invalid entry. On apply, the speed is checked with the same
gate as `edit_operation` (`validate_spindle_rpm`: kind mounts a spindle,
no tapping cycle, tool max rpm). A speed that the tool or the kind no
longer accepts is refused by the recipe's name. It is not dropped.

**Why.** Before this change, a recipe saved from an op at 7500 rpm was
applied at the tool rpm with the saved feed, which lowered the chip load
with no message. A new version for the new key follows the floor-stock
precedent (#4718, version 2). An older reader ignores keys that it does
not know. On version 1 or 2 it would load the recipe and drop the
override without a word, which is the same silent wrong cut. With
version 3 an older app refuses the file instead (Prime Directive: refuse
it visibly).

**Dropped.** (a) Keep version 1 or 2 for the optional key. Older readers
would drop the speed without a word. (b) Always write the key (`null` when
unset). This would change every saved library's bytes and gain nothing.
(c) Drop an invalid speed on apply and keep the tool speed. That is a
silent change of the cut.

**Cost to change later.** Low. The key is optional and the version ladder
is one constant. A later key can take version 4 the same way. The
unknown-version test moved from 3 to 4.
